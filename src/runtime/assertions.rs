//! All five paths share the same comparison. A host error never becomes a guest trap.
use super::*;
use crate::{
    Diagnostic,
    checker::{Assertion, CheckedModule},
};

#[derive(Debug)]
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
    pub passed: usize,
    pub failures: Vec<Diagnostic>,
}

impl TestReport {
    pub fn summary(&self) -> String {
        format!("{} passed, {} failed", self.passed, self.failures.len())
    }
}

impl CheckedModule<'_> {
    /// Probe numbers follow source order, actual before expected. An unavailable
    /// runner, malformed response or timeout aborts the run outside the oracle.
    pub fn compare_tests(
        &self,
        observe: impl FnMut(usize) -> Result<Observation, String>,
    ) -> Result<TestReport, String> {
        self.compare_since(0, observe)
    }

    fn compare_since(
        &self,
        prefix: usize,
        mut observe: impl FnMut(usize) -> Result<Observation, String>,
    ) -> Result<TestReport, String> {
        use Observation::*;
        let mut report = TestReport {
            passed: 0,
            failures: vec![],
        };
        for case in self.cases().iter().filter(|c| c.span.start >= prefix) {
            let mismatch = match case.assertion {
                Assertion::Assert { actual, expected } => {
                    let got = observe(actual)?;
                    match observe(expected)? {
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
                report.failures.push(Diagnostic::new(
                    case.span.clone(),
                    format!("test `{}`: {message}", case.name),
                ));
            } else {
                report.passed += 1;
            }
        }
        Ok(report)
    }

    pub fn run_tests(&self) -> Result<TestReport, String> {
        self.test_snapshot(0, &Store::default(), &View::default())
    }

    pub(crate) fn test_snapshot(
        &self,
        prefix: usize,
        storage: &Store,
        view: &View,
    ) -> Result<TestReport, String> {
        let words = self.test_words();
        self.compare_since(prefix, |id| {
            let probe = &self.suite.probes[id];
            let mut failure = None;
            let mut run = || {
                execute_frame(
                    Expression {
                        words: &words,
                        instructions: &probe.instructions,
                        outputs: &probe.outputs,
                    },
                    &[],
                    &mut storage.clone(),
                    &mut view.clone(),
                    None,
                    &mut failure,
                )
            };
            // A test is synchronous. Do not replay or consume the editor's worker batch.
            #[cfg(target_arch = "wasm32")]
            let run = || remote::local(run);
            match run() {
                Ok((values, _)) => Ok(Observation::Stack(
                    values.iter().map(Value::integer).collect(),
                )),
                Err(e @ ("worker startup failed" | "worker panicked" | "task cancelled")) => {
                    Err(e.into())
                }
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
    }
}
