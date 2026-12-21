//! All five paths share the same comparison. A host error never becomes a guest trap.
use super::*;
use crate::{
    Diagnostic,
    checker::{Assertion, CheckedModule},
};

pub const DEFAULT_SEED: u64 = 42;

#[derive(Debug, PartialEq, Eq)]
pub enum Observation {
    Stack(Vec<i32>),
    Trap(String),
}

impl std::fmt::Display for Observation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stack(values) => write!(f, "{values:?}"),
            Self::Trap(reason) => write!(f, "trap ({reason})"),
        }
    }
}

#[derive(Debug)]
pub struct TestReport {
    pub laws: Vec<String>,
    pub passed: usize,
    pub failures: Vec<Diagnostic>,
}

impl TestReport {
    pub fn summary(&self) -> String {
        let mut lines = self.laws.clone();
        lines.push(format!(
            "{} passed, {} failed",
            self.passed,
            self.failures.len()
        ));
        lines.join("\n")
    }
}

impl CheckedModule<'_> {
    /// Probe numbers follow source order, actual before expected. An unavailable
    /// runner, malformed response or timeout aborts the run outside the oracle.
    pub fn compare_tests(
        &self,
        mut observe: impl FnMut(usize) -> Result<Observation, String>,
    ) -> Result<TestReport, String> {
        if !self.laws().is_empty() {
            return Err("use compare_seeded for generated laws".into());
        }
        self.compare_seeded(DEFAULT_SEED, |id, _| Ok(vec![observe(id)?]))
    }

    pub fn compare_seeded(
        &self,
        seed: u64,
        observe: impl FnMut(usize, &[Vec<i32>]) -> Result<Vec<Observation>, String>,
    ) -> Result<TestReport, String> {
        self.compare_since(0, seed, observe)
    }

    pub(super) fn failure(
        &self,
        span: &crate::Span,
        message: String,
        reason: Option<&str>,
    ) -> Diagnostic {
        let mut diagnostic = Diagnostic::new(span.clone(), message);
        if let Some(reason) = reason.and_then(|s| s.strip_prefix("contract "))
            && let Some((site, call)) = reason.split_once(' ')
            && let (Ok(site), Ok(call)) = (site.parse::<usize>(), call.parse::<usize>())
        {
            let all = self
                .linked_words()
                .iter()
                .chain(&self.suite.helpers)
                .filter(|w| !matches!(w.origin, crate::checker::Origin::Library))
                .flat_map(|w| &w.instructions)
                .chain(self.suite.probes.iter().flat_map(|p| &p.instructions));
            for i in all {
                if i.span.start == site
                    && let Op::ContractCheck { post } = i.op
                {
                    diagnostic.span = i.span.clone();
                    diagnostic.message.push_str(if post {
                        " (postcondition failed)"
                    } else {
                        " (precondition failed)"
                    });
                }
                if i.span.start == call && matches!(i.op, Op::Call(_) | Op::Execute | Op::Spawn) {
                    diagnostic.call_span = Some(i.span.clone());
                }
            }
        }
        diagnostic
    }

    fn compare_since(
        &self,
        prefix: usize,
        seed: u64,
        mut batch: impl FnMut(usize, &[Vec<i32>]) -> Result<Vec<Observation>, String>,
    ) -> Result<TestReport, String> {
        use Observation::*;
        let mut observe = |id| {
            let mut values = batch(id, &[vec![]])?;
            if values.len() != 1 {
                return Err("invalid assertion observation count".to_string());
            }
            Ok(values.pop().unwrap())
        };
        let mut report = TestReport {
            laws: vec![],
            passed: 0,
            failures: vec![],
        };
        for case in self.cases().iter().filter(|c| c.span.start >= prefix) {
            let mut trap = None;
            let mismatch = match case.assertion {
                Assertion::Assert { actual, expected } => {
                    let got = observe(actual)?;
                    let want = observe(expected)?;
                    if let Trap(reason) = &got {
                        trap = Some(reason.clone());
                    }
                    if let Trap(reason) = &want {
                        trap = Some(reason.clone());
                    }
                    match want {
                        Trap(reason) => Some(format!(
                            "expected expression trapped ({reason}), actual {got}"
                        )),
                        Stack(want) if matches!(&got, Stack(v) if *v == want) => None,
                        Stack(want) => Some(format!("expected {want:?}, actual {got}")),
                    }
                }
                Assertion::ExpectTrap { actual } => match observe(actual)? {
                    Trap(_) => None,
                    got => Some(format!("expected trap, actual {got}")),
                },
            };
            if let Some(message) = mismatch {
                report.failures.push(self.failure(
                    &case.span,
                    format!("test `{}`: {message}", case.name),
                    trap.as_deref(),
                ));
            } else {
                report.passed += 1;
            }
        }
        self.run_laws(prefix, seed, &mut batch, &mut report)?;
        Ok(report)
    }

    pub fn run_tests(&self) -> Result<TestReport, String> {
        self.run_tests_seeded(DEFAULT_SEED)
    }

    pub fn run_tests_seeded(&self, seed: u64) -> Result<TestReport, String> {
        self.test_snapshot(0, &Store::default(), &View::default(), seed, || false)
    }

    pub(crate) fn test_snapshot(
        &self,
        prefix: usize,
        storage: &Store,
        view: &View,
        seed: u64,
        cancelled: impl Fn() -> bool,
    ) -> Result<TestReport, String> {
        self.compare_since(
            prefix,
            seed,
            self.interpreter(storage.clone(), view.clone(), cancelled),
        )
    }
    pub(crate) fn isolated(
        &self,
    ) -> impl FnMut(usize, &[Vec<i32>]) -> Result<Vec<Observation>, String> {
        let storage = Store::default();
        let view = View::default();
        self.interpreter(storage, view, || false)
    }

    fn interpreter(
        &self,
        storage: Store,
        view: View,
        cancelled: impl Fn() -> bool,
    ) -> impl FnMut(usize, &[Vec<i32>]) -> Result<Vec<Observation>, String> {
        let words = self.test_words();
        move |id, tuples| {
            tuples
                .iter()
                .map(|tuple| {
                    if cancelled() {
                        return Err("test run cancelled".into());
                    }
                    let args = tuple.iter().copied().map(Value::Int).collect::<Vec<_>>();
                    let probe = &self.suite.probes[id];
                    let mut failure = None;
                    let run = || {
                        execute_frame(
                            Expression {
                                words: &words,
                                instructions: &probe.instructions,
                                outputs: &probe.outputs,
                            },
                            &args,
                            &mut storage.clone(),
                            &mut view.clone(),
                            None,
                            &mut failure,
                        )
                    };
                    // A test is synchronous. Do not replay or consume the editor's worker batch.
                    #[cfg(target_arch = "wasm32")]
                    let run = || remote::local(run);
                    #[cfg(not(target_arch = "wasm32"))]
                    let mut run = run;
                    match run() {
                        Ok((values, _)) => Ok(Observation::Stack(
                            values.iter().map(Value::integer).collect(),
                        )),
                        Err(
                            e @ ("worker startup failed" | "worker panicked" | "task cancelled"),
                        ) => Err(e.into()),
                        Err(e) => Ok(Observation::Trap(if let Some(d) = failure {
                            format!(
                                "contract {} {}",
                                d.span.start,
                                d.call_span.unwrap_or_default().start
                            )
                        } else {
                            e.into()
                        })),
                    }
                })
                .collect()
        }
    }
}
