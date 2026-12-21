//! The proposer never supplies a verdict. Only this gate accepts a candidate.
use super::lock::{SEED, SPLIT};
use crate::{
    Observation, TestReport,
    checker::{
        Assertion, CheckedModule,
        goals::{Program, shape},
    },
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    Shape,
    Check,
    Examples,
    Contracts,
    Laws,
    Withheld,
    Agreement,
}
#[derive(Debug)]
pub(super) struct Failure {
    pub stage: Stage,
    pub reason: String,
    pub inconclusive: bool,
    pub hidden: bool,
}
impl Failure {
    fn new(stage: Stage, reason: impl Into<String>) -> Self {
        Self {
            stage,
            reason: reason.into(),
            inconclusive: false,
            hidden: false,
        }
    }
    fn limit(stage: Stage, reason: impl Into<String>) -> Self {
        Self {
            inconclusive: true,
            ..Self::new(stage, reason)
        }
    }
}

pub(super) fn hidden(size: usize) -> BTreeSet<usize> {
    // Split v1. Partial Fisher-Yates on indices only, with fixed-width arithmetic.
    let mut indices: Vec<_> = (0..size).collect();
    let mut seed = SPLIT;
    for i in 0..size / 3 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        indices.swap(i, i + ((seed >> 32) as usize % (size - i)));
    }
    indices[..size / 3].iter().copied().collect()
}

fn direct(m: &CheckedModule<'_>, probes: &[usize]) -> Result<Vec<Observation>, String> {
    use wasmi::{Config, Engine, Linker, Module, Store, StoreLimitsBuilder, core::TrapCode};
    if probes.is_empty() {
        return Ok(vec![]);
    }
    let bytes = crate::backend::emit_wasm_tests(m)?;
    if bytes.len() > 4 * 1024 * 1024 {
        return Err("direct module exceeds 4 MiB".into());
    }
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, &bytes[..]).map_err(|e| e.to_string())?;
    let linker = Linker::new(&engine);
    let mut result = vec![];
    for &id in probes {
        let limits = StoreLimitsBuilder::new()
            .memory_size(64 * 1024 * 1024)
            .build();
        let mut store = Store::new(&engine, limits);
        store.limiter(|s| s);
        store.set_fuel(4_000_000).map_err(|e| e.to_string())?;
        let guest = linker
            .instantiate(&mut store, &module)
            .map_err(|e| e.to_string())?
            .ensure_no_start(&mut store)
            .map_err(|e| e.to_string())?;
        let invoke = guest
            .get_typed_func::<(), ()>(&store, &format!("__kf_test_{id}"))
            .map_err(|e| e.to_string())?;
        let observed = match invoke.call(&mut store, ()) {
            Ok(()) => {
                let mut stack = vec![];
                for i in 0..m.suite.probes[id].outputs.len() {
                    let read = guest
                        .get_typed_func::<(), i32>(&store, &format!("__kf_slot_{i}"))
                        .map_err(|e| e.to_string())?;
                    stack.push(read.call(&mut store, ()).map_err(|e| e.to_string())?);
                }
                Observation::Stack(stack)
            }
            Err(e) if e.as_trap_code() == Some(TrapCode::IntegerDivisionByZero) => {
                Observation::Trap("division by zero".into())
            }
            Err(e) => return Err(format!("direct execution limit or unclassified trap: {e}")),
        };
        result.push(observed);
    }
    Ok(result)
}

type Verdict = Result<[usize; 3], Failure>;
pub(super) fn check(p: &Program<'_>, n: usize, body: &str) -> Verdict {
    with_direct(p, n, body, direct)
}

pub(super) fn with_direct(
    p: &Program<'_>,
    n: usize,
    body: &str,
    compare: impl FnOnce(&CheckedModule<'_>, &[usize]) -> Result<Vec<Observation>, String>,
) -> Verdict {
    use Stage::*;
    let goal = &p.input.goals[n];
    let plan = &p.plans[n];
    shape(body, plan, goal)
        .map_err(|d| Failure::new(Shape, format!("body byte {} · {}", d.span.start, d.message)))?;
    if goal.cases.is_empty() && plan.laws.is_empty() {
        return Err(Failure::new(Shape, "goal needs examples or a law"));
    }
    if goal.cases.len() > 128 || plan.laws.len() > 16 {
        return Err(Failure::limit(Shape, "exceeds 128 examples or 16 laws"));
    }
    let module = p.candidate(n, body).map_err(|d| {
        let base = p.source.len() + 1;
        let mut message = d.message;
        if let Some(byte) = d.span.start.checked_sub(base) {
            message.push_str(&format!(" at body byte {byte}"));
        }
        if let Some(byte) = d.borrow_span.and_then(|s| s.start.checked_sub(base)) {
            message.push_str(&format!(" · loan at byte {byte}"));
        }
        Failure::new(Check, message)
    })?;
    let withheld = hidden(goal.cases.len());
    let mut interpreter = module.isolated();
    let mut ids = vec![];
    let mut observations = vec![];
    for private in [false, true] {
        let stage = if private { Withheld } else { Examples };
        for (index, case) in module
            .cases()
            .iter()
            .enumerate()
            .filter(|(i, _)| withheld.contains(i) == private)
        {
            let mut verify = || {
                let mut probe = |id| {
                    let mut result =
                        interpreter(id, &[vec![]]).map_err(|e| Failure::limit(stage, e))?;
                    let obs = result.pop().unwrap();
                    if let Observation::Trap(reason) = &obs {
                        if reason.starts_with("contract ") {
                            return Err(Failure::new(Contracts, "contract failed"));
                        }
                        if reason != "division by zero" {
                            return Err(Failure::limit(stage, reason));
                        }
                    }
                    ids.push(id);
                    observations.push(obs);
                    Ok(observations.len() - 1)
                };
                let matched = match case.assertion {
                    Assertion::Assert { actual, expected } => {
                        let a = probe(actual)?;
                        let e = probe(expected)?;
                        matches!(&observations[a], Observation::Stack(_))
                            && observations[a] == observations[e]
                    }
                    Assertion::ExpectTrap { actual } => {
                        let a = probe(actual)?;
                        matches!(&observations[a], Observation::Trap(_))
                    }
                };
                if matched {
                    Ok(())
                } else {
                    Err(Failure::new(
                        stage,
                        format!("example {} did not match", index + 1),
                    ))
                }
            };
            verify().map_err(|mut e| {
                e.hidden = private;
                e
            })?;
        }
        if !private && !module.laws().is_empty() {
            let mut report = TestReport {
                passed: 0,
                laws: vec![],
                failures: vec![],
            };
            module
                .run_laws(0, SEED, &mut interpreter, &mut report)
                .map_err(|e| Failure::limit(Laws, e))?;
            if let Some(error) = report.failures.first() {
                let stage = if error.message.contains("contract ") {
                    Contracts
                } else {
                    Laws
                };
                return Err(if error.message.contains("budget exceeded") {
                    Failure::limit(stage, &error.message)
                } else {
                    Failure::new(stage, &error.message)
                });
            }
        }
    }
    let actual = compare(&module, &ids).map_err(|e| Failure::limit(Agreement, e))?;
    if observations != actual {
        let first = observations
            .iter()
            .zip(&actual)
            .position(|(a, b)| a != b)
            .unwrap_or(actual.len().min(observations.len()));
        return Err(Failure {
            hidden: true,
            ..Failure::new(
                Agreement,
                format!("direct divergence at observation {first}"),
            )
        });
    }
    Ok([
        goal.cases.len() - withheld.len(),
        module.laws().len(),
        withheld.len(),
    ])
}
