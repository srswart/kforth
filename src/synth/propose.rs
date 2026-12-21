//! Proposals see only public specification fields and safe feedback.
use super::{
    gate,
    lock::{Entry, Provenance, SEED, identity},
};
use crate::{checker::goals::Program, packages::lockfile::digest};
use serde::Serialize;
use std::collections::BTreeMap;

pub(super) const BATCH: usize = 512;
const ROUNDS: usize = 8;
#[derive(Clone, Serialize)]
pub(super) struct Request {
    goal: String,
    signature: String,
    intent: String,
    loops: bool,
    vocabulary: BTreeMap<String, String>,
    clauses: Vec<String>,
    examples: Vec<String>,
    laws: Vec<String>,
    repair: Option<(String, String)>,
}
impl Request {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn public(&self) -> Self {
        use crate::syntax::goals::visible;
        let mut data = self.clone();
        data.signature = visible(&data.signature, true);
        for text in data.examples.iter_mut().chain(&mut data.clauses) {
            *text = visible(text, false);
        }
        for law in &mut data.laws {
            *law = visible(law, true);
        }
        // Raw compiler errors can include spans, source names and law witnesses.
        // Body-relative offsets are safe. Withheld feedback is just a stage.
        if let Some((_, error)) = &mut data.repair {
            let stage = error.split(" · ").next().unwrap_or_default();
            let mut safe = stage.to_string();
            if matches!(stage, "Shape" | "Check") {
                safe.push_str(if stage == "Shape" {
                    " · use only permitted words and balanced syntax"
                } else {
                    " · check stack types, loans and return stack"
                });
                for label in ["body byte ", "loan at byte "] {
                    if let Some((_, suffix)) = error.split_once(label) {
                        let digits: String =
                            suffix.chars().take_while(char::is_ascii_digit).collect();
                        if !digits.is_empty() {
                            safe.push_str(&format!(" · {label}{digits}"))
                        }
                    }
                }
            }
            *error = safe;
        }
        data
    }
    pub(super) fn new(p: &Program<'_>, n: usize) -> Self {
        let g = &p.input.goals[n];
        let plan = &p.plans[n];
        let def = &p.input.definitions[g.index];
        let hidden = gate::hidden(g.cases.len());
        let mut vocabulary = plan.vocab.clone();
        for (name, _, help) in crate::checker::primitives() {
            if let Some(effect) = vocabulary.get_mut(name) {
                effect.push_str("  ");
                effect.push_str(help);
            }
        }
        Self {
            goal: g.path.clone(),
            signature: p.source[g.signature.clone()].to_owned(),
            intent: g.intent.as_ref().map_or("", |i| i.value).into(),
            loops: g.loops.is_some(),
            vocabulary,
            clauses: crate::syntax::goals::Goal::clauses(def)
                .map(|s| p.source[s].into())
                .collect(),
            examples: g
                .cases
                .iter()
                .enumerate()
                .filter(|(i, _)| !hidden.contains(i))
                .map(|(_, c)| p.source[c.span.clone()].into())
                .collect(),
            laws: plan
                .laws
                .iter()
                .map(|&i| {
                    let d = &p.input.laws[i];
                    p.source[d.name.span.start..d.end.end].into()
                })
                .collect(),
            repair: None,
        }
    }
}
pub(super) trait Proposer {
    fn propose(&mut self, request: &Request) -> Result<Vec<String>, String>;
    fn stop_at_first(&self) -> bool {
        self.ordered()
    }
    fn ordered(&self) -> bool {
        false
    }
}
impl<F: FnMut(&Request) -> Result<Vec<String>, String>> Proposer for F {
    fn propose(&mut self, req: &Request) -> Result<Vec<String>, String> {
        self(req)
    }
}
pub(super) struct Replay(std::vec::IntoIter<Vec<String>>);
impl Replay {
    pub fn new(rounds: Vec<Vec<String>>) -> Self {
        Self(rounds.into_iter())
    }
}
impl Proposer for Replay {
    fn propose(&mut self, _: &Request) -> Result<Vec<String>, String> {
        Ok(self.0.next().unwrap_or_default())
    }
}

#[derive(Debug, Serialize)]
pub(super) struct Attempt {
    round: usize,
    attempt: usize,
    body: String,
    seed: u64,
    outcome: String,
    inconclusive: bool,
    #[cfg(not(target_arch = "wasm32"))]
    gate_ns: u64,
}
#[derive(Debug)]
pub(super) struct Found {
    pub entry: Entry,
    pub trace: Vec<Attempt>,
}

pub(super) fn search(
    p: &Program<'_>,
    n: usize,
    proposer: &mut dyn Proposer,
    time: u64,
    cancel: impl Fn() -> bool,
) -> Result<Found, String> {
    record(p, n, proposer, time, cancel, &mut Audit::default())
}

#[derive(Default)]
pub(super) struct Audit {
    pub attempts: Vec<Attempt>,
    pub exhausted: bool,
}
pub(super) fn record(
    p: &Program<'_>,
    n: usize,
    proposer: &mut dyn Proposer,
    time: u64,
    cancel: impl Fn() -> bool,
    audit: &mut Audit,
) -> Result<Found, String> {
    let mut request = Request::new(p, n);
    if request.examples.is_empty() && request.laws.is_empty() {
        return Err("goal needs examples or a law".into());
    }
    let bytes = serde_json::to_vec(&request).unwrap();
    if bytes.len() > 65536 {
        return Err("request exceeds 64 KiB".into());
    }
    let prompt = digest(bytes);
    let trace = &mut audit.attempts;
    let mut best = None;
    let mut rounds = 0;
    let mut last = String::new();
    let mut limit = None;
    'rounds: for round in 1..=ROUNDS {
        if cancel() {
            return Err("solve cancelled".into());
        }
        let batch = proposer.propose(&request)?;
        if batch.is_empty() {
            break;
        }
        if batch.len() > BATCH
            || batch.iter().any(|s| s.len() > 2048)
            || batch.iter().map(String::len).sum::<usize>() > 64 * 1024
        {
            return Err("oversized proposal batch".into());
        }
        rounds = round;
        for body in batch {
            if cancel() {
                return Err("solve cancelled".into());
            }
            let attempt = trace.len() + 1;
            #[cfg(not(target_arch = "wasm32"))]
            let start = std::time::Instant::now();
            let result = gate::check(p, n, &body);
            #[cfg(not(target_arch = "wasm32"))]
            let gate_ns = start.elapsed().as_nanos() as u64;
            let outcome = match &result {
                Ok(_) => "accepted".into(),
                Err(e) => {
                    let mut msg = format!("{:?}", e.stage);
                    if !e.hidden {
                        msg.push_str(" · ");
                        msg.extend(e.reason.chars().take(240));
                    }
                    if e.inconclusive {
                        limit = Some(msg.clone());
                    }
                    if e.stage == gate::Stage::Agreement && !e.inconclusive {
                        return Err(format!(
                            "direct divergence at attempt {attempt}, seed {SEED}. Reproduce with body {body:?}"
                        ));
                    }
                    last = msg.clone();
                    request.repair = Some((body.clone(), msg.clone()));
                    msg
                }
            };
            trace.push(Attempt {
                round,
                attempt,
                body: body.clone(),
                seed: SEED,
                outcome,
                inconclusive: result.as_ref().is_err_and(|e| e.inconclusive),
                #[cfg(not(target_arch = "wasm32"))]
                gate_ns,
            });
            if let Ok(counts) = result {
                let length = crate::syntax::goals::lexemes(&body).unwrap().len();
                if best.as_ref().is_none_or(|(words, _, _)| length < *words) {
                    best = Some((length, body, counts));
                }
                if proposer.stop_at_first() {
                    break 'rounds;
                }
            }
        }
    }
    if cancel() {
        return Err("solve cancelled".into());
    }
    let Some((_, body, counts)) = best else {
        audit.exhausted = true;
        let reason = limit.map_or(last, |m| format!("inconclusive · {m}"));
        return Err(format!(
            "search exhausted after {} in {}, 0 HTTP calls · {reason}",
            super::count(trace.len(), "attempt"),
            super::count(rounds, "round")
        ));
    };
    let origin = Provenance {
        proposer: if proposer.ordered() {
            "enumerate"
        } else {
            "replay"
        }
        .into(),
        attempts: trace.len(),
        rounds,
        prompt,
        unix_seconds: time,
        model: None,
    };
    Ok(Found {
        entry: Entry::record(&request.goal, &body, identity(p, n), origin, counts),
        trace: std::mem::take(trace),
    })
}
