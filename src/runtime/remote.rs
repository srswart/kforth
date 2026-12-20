//! The browser retries a transaction from its original session. One batch
//! contains every spawn encountered before the first unresolved join.
use super::{
    tasks,
    worker::{self, Payload},
    *,
};
use serde_json::{Value as Json, json};
use std::cell::RefCell;

const WAIT: &str = "waiting for worker";
const INVALID: &str = "invalid worker payload";

#[derive(Default)]
struct Batch {
    dictionary: String,
    ready: std::collections::VecDeque<Json>,
    requests: Vec<Json>,
}

thread_local! {
    static BATCH: RefCell<Option<Batch>> = const { RefCell::new(None) };
}

pub fn attempt(
    ready: Vec<Json>,
    run: impl FnOnce() -> Result<Option<String>, String>,
) -> Result<Result<Option<String>, String>, Json> {
    BATCH.set(Some(Batch {
        ready: ready.into(),
        ..Batch::default()
    }));
    let result = run();
    let batch = BATCH.take().unwrap();
    if result.as_ref().is_err_and(|s| s == WAIT) {
        Err(json!({"dictionary":batch.dictionary,"jobs":batch.requests}))
    } else {
        Ok(result)
    }
}

pub(super) fn dictionary(source: &str) {
    BATCH.with_borrow_mut(|batch| {
        if let Some(b) = batch {
            b.dictionary = source.to_owned();
        }
    });
}

fn encode(value: &Payload) -> Json {
    match value {
        Payload::Number(n) => json!(n),
        Payload::Text(s) => json!(s),
        Payload::Record(_, fields) => Json::Array(fields.iter().map(encode).collect()),
    }
}

fn decode(value: &Json, ty: Type, words: &[Word<'_>]) -> Result<Payload, &'static str> {
    match ty {
        Type::I32 => value
            .as_i64()
            .and_then(|v| i32::try_from(v).ok())
            .map(Payload::Number)
            .ok_or(INVALID),
        Type::String => Ok(Payload::Text(value.as_str().ok_or(INVALID)?.to_owned())),
        Type::Record(record) if ty.transfer().is_some() => {
            let ctor = words
                .iter()
                .find(|w| w.path == record.name())
                .ok_or(INVALID)?;
            let fields = value
                .as_array()
                .filter(|a| a.len() == ctor.inputs.len())
                .ok_or(INVALID)?;
            Ok(Payload::Record(
                record,
                fields
                    .iter()
                    .zip(&ctor.inputs)
                    .map(|(v, t)| decode(v, t.ty, words))
                    .collect::<Result<_, _>>()?,
            ))
        }
        _ => Err(INVALID),
    }
}

pub(super) fn dispatch(
    words: &[Word<'_>],
    target: usize,
    input: Payload,
) -> Result<Payload, &'static str> {
    let response = BATCH.with_borrow_mut(|batch| {
        let b = batch.as_mut()?;
        if let Some(value) = b.ready.pop_front() {
            return Some(Ok(value));
        }
        b.requests.push(json!([target, encode(&input)]));
        Some(Err(WAIT))
    });
    let Some(reply) = response else {
        return worker::run(words, target, input);
    };
    let (id, usage, output): (usize, [usize; 3], Json) =
        serde_json::from_value(reply?).map_err(|_| INVALID)?;
    if id != target {
        return Err(INVALID);
    }
    tasks::absorb(usage)?;
    decode(&output, words[target].output.ok_or(INVALID)?.ty, words)
}

// No slot numbers, Rc values or references to the caller's memory are decoded.
pub fn execute(source: &str) -> Option<Json> {
    let (dictionary, (target, input)): (String, (usize, Json)) =
        serde_json::from_str(source).ok()?;
    if dictionary.len() > crate::repl::MAX_INPUT {
        return None;
    }
    let module = crate::check(&dictionary).ok()?;
    let words = module.linked_words();
    let word = module.words().get(target)?;
    if !crate::checker::worker_target(target, words) {
        return None;
    }
    let input = decode(&input, word.inputs[0].ty, words).ok()?;
    tasks::begin();
    let answer = worker::run(words, target, input).ok()?;
    Some(json!([target, tasks::usage(), encode(&answer)]))
}

/// Run scoped test tasks inline without using the browser's retry protocol.
pub(super) fn local<T>(run: impl FnOnce() -> T) -> T {
    let batch = BATCH.take();
    let result = run();
    BATCH.set(batch);
    result
}
