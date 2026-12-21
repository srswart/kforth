//! Native research entry points. The scorer is deliberately a separate call.
//! No oracle, expected body or lock is an argument to a search.
use super::{
    enumerate::Enumeration,
    model::{Transport, generate},
    propose::{self, Audit},
    *,
};
use serde_json::{Value, json};
use std::time::Instant;

pub fn search(source: &str, condition: &str, client: &mut dyn Transport) -> Result<Value, String> {
    let p = inspect(source).map_err(|e| e.message)?;
    if p.input.goals.len() != 1 || !matches!(condition, "A" | "B" | "C" | "D") {
        return Err("expected one goal and one valid condition".into());
    }
    let start = Instant::now();
    let mut audit = Audit::default();
    let mut attempts = Vec::new();
    let local = matches!(condition, "A" | "D");
    let enumeration = if local {
        let result = propose::record(&p, 0, &mut Enumeration::new(&p, 0), 0, || false, &mut audit);
        attempts.append(&mut audit.attempts);
        Some(result)
    } else {
        None
    };
    let enum_ns = if local { start.elapsed().as_nanos() } else { 0 };
    let prefix = attempts.len()
        + enumeration
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map_or(0, |found| found.trace.len());
    let result = if let Some(result) = enumeration.filter(|_| condition == "A" || !audit.exhausted)
    {
        result
    } else {
        audit = Audit::default();
        let r = generate(&p, 0, client, 0, || false, &mut audit);
        attempts.append(&mut audit.attempts);
        r
    };
    let (winner, status) = match result {
        Ok(mut found) => {
            attempts.append(&mut found.trace);
            (Some(found.entry.body), "accepted")
        }
        Err(e) if e.contains("direct divergence") => return Err("direct disagreement".into()),
        Err(e) if e.contains("inconclusive") => (None, "unsupported"),
        Err(_) if audit.exhausted => (None, "exhausted"),
        Err(e) if e.ends_with("model refusal") => (None, "refusal"),
        Err(e) if e.ends_with("trial cap") => (None, "exhausted"),
        Err(e) if e.ends_with("transport failed") => (None, "infrastructure"),
        Err(_) => (None, "no_answer"),
    };
    let elapsed = start.elapsed().as_nanos();
    Ok(
        json!({"winner":winner,"status":status,"attempts":attempts,"enumerated":prefix,
        "seed":lock::SEED,"split":lock::SPLIT,"elapsed_ns":elapsed,"enum_ns":enum_ns}),
    )
}

/// Build a fresh, ordinary definition. No public assertions determine the
/// outcome. Failure to build or run the independent scorer is indeterminate.
pub fn score(source: &str, body: &str, oracle: &str) -> Result<bool, String> {
    let p = inspect(source).map_err(|e| e.message)?;
    if p.input.goals.len() != 1 || !p.input.tests.is_empty() {
        return Err("invalid oracle input".into());
    }
    let goal = &p.input.goals[0];
    let def = &p.input.definitions[goal.index];
    p.candidate(0, body).map_err(|e| e.message)?;
    let code = format!(
        "{} : {} {} {} ;\n{}",
        &source[..goal.start.start],
        def.name.value,
        &source[goal.signature.clone()],
        body,
        oracle
    );
    let report = crate::check(&code).map_err(|e| e.message)?.run_tests()?;
    if report
        .failures
        .iter()
        .any(|e| e.message.contains("budget") || e.message.contains("limit"))
    {
        return Err("oracle resource limit".into());
    }
    if report.passed == 0 && report.failures.is_empty() {
        return Err("empty oracle".into());
    }
    Ok(report.failures.is_empty())
}

pub fn verify(source: &str, body: &str) -> Result<bool, String> {
    let p = inspect(source).map_err(|e| e.message)?;
    if p.input.goals.len() != 1 {
        return Err("expected one goal".into());
    }
    Ok(gate::check(&p, 0, body).is_ok())
}
