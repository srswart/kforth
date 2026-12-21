//! One canonical JSON object per qualified name. Never treat a digest as a verdict.
use crate::{
    checker::goals::{MAX_WORDS, Program},
    packages::lockfile::{self, digest},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub const FILE: &str = "kforth.solve.lock";
const HEADER: &str = "kforth-solve 1 sha256\n";
pub(super) const SEED: u64 = 42;
pub(super) const SPLIT: u64 = 42;
const POLICY: &str = "gate-1 split-1 laws-1";
pub(super) type Lock = BTreeMap<String, Entry>;
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub(super) struct Provenance {
    pub proposer: String,
    pub attempts: usize,
    pub rounds: usize,
    pub prompt: String,
    pub unix_seconds: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    pub goal: String,
    pub spec: String,
    pub vocabulary: String,
    pub body: String,
    pub hash: String,
    pub policy: String,
    pub split_seed: u64,
    pub law_seed: u64,
    pub passed: [usize; 3],
    pub origin: Provenance,
}
impl Entry {
    pub(super) fn record(
        name: &str,
        body: &str,
        (spec, vocabulary): (String, String),
        origin: Provenance,
        passed: [usize; 3],
    ) -> Self {
        Self {
            goal: name.into(),
            spec,
            vocabulary,
            body: body.into(),
            hash: digest(body),
            policy: POLICY.into(),
            split_seed: SPLIT,
            law_seed: SEED,
            passed,
            origin,
        }
    }
}

pub(super) fn encode(entries: &Lock) -> Result<String, String> {
    let mut text = String::from(HEADER);
    for entry in entries.values() {
        text.push_str(&serde_json::to_string(entry).map_err(|e| e.to_string())?);
        text.push('\n');
        if text.len() as u64 > lockfile::MAX_LOCK {
            return Err("solution lock exceeds 4 MiB".into());
        }
    }
    Ok(text)
}
pub(super) fn decode(text: &str) -> Result<Lock, String> {
    let mut out = Lock::new();
    for line in lockfile::lines(text, HEADER)? {
        if line.len() > 16384 || out.len() >= 1024 {
            return Err("oversized solution lock entry or count".into());
        }
        let e: Entry = serde_json::from_str(line).map_err(|_| "invalid solution record")?;
        if !e.goal.split("::").all(crate::syntax::identifier)
            || e.goal != e.goal.to_ascii_lowercase()
            || e.goal.matches("::").count() > 1
            || [&e.spec, &e.vocabulary, &e.origin.prompt].iter().any(|s| {
                s.len() != 64
                    || !s
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            })
            || e.body.len() > 2048
            || e.hash != digest(&e.body)
            || e.policy != POLICY
            || e.law_seed != SEED
            || e.split_seed != SPLIT
            || !match (e.origin.proposer.as_str(), &e.origin.model) {
                ("enumerate" | "replay", None) => true,
                ("openai" | "anthropic", Some(id)) => {
                    valid_model(id) && e.origin.attempts == e.origin.rounds
                }
                _ => false,
            }
            || !(1..=8).contains(&e.origin.rounds)
            || !(1..=4096).contains(&e.origin.attempts)
        {
            return Err("invalid solution identity, policy or body hash".into());
        }
        if out.insert(e.goal.clone(), e).is_some() {
            return Err("duplicate solution".into());
        }
    }
    if encode(&out)? != text {
        return Err("noncanonical solution lock".into());
    }
    Ok(out)
}

pub(super) fn identity(p: &Program<'_>, n: usize) -> (String, String) {
    let g = &p.input.goals[n];
    let def = &p.input.definitions[g.index];
    let plan = &p.plans[n];
    let text = |span: crate::Span| crate::syntax::goals::canonical(&p.source[span]);
    let clauses = crate::syntax::goals::Goal::clauses(def)
        .map(text)
        .collect::<Vec<_>>();
    let examples = g
        .cases
        .iter()
        .map(|c| text(c.span.clone()))
        .collect::<Vec<_>>();
    let laws = plan
        .laws
        .iter()
        .map(|&j| {
            let l = &p.input.laws[j];
            (
                p.input.names.path(&l.name).to_ascii_lowercase(),
                text(l.name.span.start..l.end.end),
            )
        })
        .collect::<Vec<_>>();
    let using = g
        .using
        .iter()
        .map(|t| t.value.to_ascii_lowercase())
        .collect::<Vec<_>>();
    let spec = serde_json::json!([
        POLICY,
        MAX_WORDS,
        512,
        2048,
        SPLIT,
        SEED,
        g.path,
        text(g.signature.clone()),
        using,
        g.loops.is_some(),
        clauses,
        examples,
        laws
    ]);
    (
        digest(spec.to_string()),
        digest(serde_json::to_vec(&plan.vocab).unwrap()),
    )
}

pub(super) fn valid_model(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._:/".contains(&b))
}
