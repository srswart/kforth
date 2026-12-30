//! Provider envelopes are native-only. No transport or credentials in the language engine.
use super::propose::{Proposer, Request};
use crate::{packages::lockfile::digest, syntax::goals};
use serde::Deserialize;
use serde_json::{Value, json};

const LIMIT: usize = 65536;
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Openai,
    Anthropic,
}

/// Optional wire differences for compatible Chat Completions servers.
#[derive(Clone, Copy, Debug, Default)]
pub struct WireOptions {
    pub legacy_max_tokens: bool,
    pub omit_temperature: bool,
}

impl WireOptions {
    pub fn fields(self, protocol: Protocol, tokens: u32) -> Value {
        let field = if protocol == Protocol::Anthropic || self.legacy_max_tokens {
            "max_tokens"
        } else {
            "max_completion_tokens"
        };
        let mut fields = json!({field: tokens});
        if !self.omit_temperature {
            fields["temperature"] = json!(0);
        }
        fields
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReplyFormat {
    Strict,
    Interactive,
}
impl ReplyFormat {
    fn body(self, text: &str) -> &str {
        if self == Self::Strict {
            return text;
        }
        let trimmed = text.trim();
        if let Some((opening, rest)) = trimmed.split_once('\n')
            && matches!(opening, "```" | "```forth" | "```kforth")
            && let Some(body) = rest.strip_suffix("\n```")
        {
            return body;
        }
        trimmed
            .strip_prefix('`')
            .and_then(|s| s.strip_suffix('`'))
            .unwrap_or(trimmed)
    }
}
impl Protocol {
    pub fn name(self) -> &'static str {
        match self {
            Self::Openai => "openai",
            Self::Anthropic => "anthropic",
        }
    }
    fn encode(
        self,
        request: &Request,
        model: &str,
        tokens: u32,
        options: WireOptions,
    ) -> Result<Vec<u8>, String> {
        // Include short worked traces, never answers from the private corpus.
        let primer: Value =
            serde_json::from_str(include_str!("../../tests/evaluation/primer.json")).unwrap();
        let system = format!(
            "Write one kforth body line only. No definition, comments, semicolon or markdown. Use listed words, integers and if else then. Top at right. Forth true = -1. {} {} {} {}",
            primer[1]["source"].as_str().unwrap(),
            primer[1]["steps"].as_str().unwrap(),
            primer[4]["source"].as_str().unwrap(),
            primer[4]["goal"].as_str().unwrap()
        );
        let data = request.public();
        let user = json!({"role":"user","content":serde_json::to_string(&data).unwrap()});
        let mut message = match self {
            Self::Openai => {
                json!({"model":model,"messages":[{"role":"system","content":system},user]})
            }
            Self::Anthropic => {
                json!({"model":model,"system":system,"messages":[user]})
            }
        };
        message
            .as_object_mut()
            .unwrap()
            .extend(options.fields(self, tokens).as_object().unwrap().clone());
        let bytes = serde_json::to_vec(&message).unwrap();
        if bytes.len() > LIMIT {
            return Err("model request exceeds 64 KiB".into());
        }
        Ok(bytes)
    }
    fn decode(self, bytes: &[u8], format: ReplyFormat) -> Result<String, String> {
        if bytes.len() > LIMIT {
            return Err("oversized model response".into());
        }
        let data: Value = serde_json::from_slice(bytes).map_err(|_| "invalid provider JSON")?;
        let only = |key: &str| {
            data[key]
                .as_array()
                .filter(|a| a.len() == 1)
                .map(|a| &a[0])
                .ok_or("expected a single response")
        };
        let text = match self {
            Self::Openai => {
                let c = only("choices")?;
                if !c["message"]["refusal"].is_null() {
                    return Err("model refusal".into());
                }
                if c["finish_reason"] != "stop"
                    || !(c["message"]["tool_calls"].is_null()
                        || (format == ReplyFormat::Interactive
                            && c["message"]["tool_calls"]
                                .as_array()
                                .is_some_and(Vec::is_empty)))
                    || !c["message"]["function_call"].is_null()
                {
                    return Err("incomplete or non-text model response".into());
                }
                &c["message"]["content"]
            }
            Self::Anthropic => {
                if data["stop_reason"] == "refusal" {
                    return Err("model refusal".into());
                }
                let block = only("content")?;
                if data["stop_reason"] != "end_turn" || block["type"] != "text" {
                    return Err("incomplete or non-text model response".into());
                }
                &block["text"]
            }
        }
        .as_str()
        .ok_or("missing model text")?;
        let text = format.body(text);
        if text.is_empty()
            || text.len() > 2048
            || text.contains(['`', ';', '\\'])
            || text.chars().any(char::is_control)
            || goals::body(text).is_err()
        {
            return Err("expected one kforth body line".into());
        }
        Ok(text.to_owned())
    }
}

/// A transport is supplied by the explicitly selected caller. The engine
/// knows the model identity but never needs its API key or endpoint.
pub trait Transport {
    fn settings(&self) -> (Protocol, &str, u32);
    fn wire_options(&self) -> WireOptions {
        WireOptions::default()
    }
    /// Network transports count dispatched calls separately from proposals.
    fn dispatched(&self) -> Option<usize> {
        None
    }
    fn send(&mut self, request: &[u8]) -> Result<Vec<u8>, String>;
}
struct Remote<'a> {
    pub client: &'a mut dyn Transport,
    format: ReplyFormat,
    pub prompt: String,
    pub calls: usize,
}
impl Proposer for Remote<'_> {
    fn propose(&mut self, request: &Request) -> Result<Vec<String>, String> {
        let (protocol, model, tokens) = self.client.settings();
        let bytes = protocol.encode(request, model, tokens, self.client.wire_options())?;
        self.prompt = digest(&bytes);
        self.calls += 1;
        let response = self.client.send(&bytes)?;
        Ok(vec![protocol.decode(&response, self.format)?])
    }
    fn stop_at_first(&self) -> bool {
        true
    }
}
pub fn solve(
    source: &str,
    previous: Option<&str>,
    goal: Option<&str>,
    time: u64,
    cancel: impl Fn() -> bool,
    transport: &mut dyn Transport,
) -> Result<super::Update, String> {
    super::solve_inner(source, previous, goal, None, time, cancel, Some(transport))
}
/// Explicit interactive generation uses the model even for enumerable goals.
pub(crate) fn word(
    source: &str,
    name: &str,
    client: &mut dyn Transport,
    cancel: impl Fn() -> bool,
) -> Result<super::Update, String> {
    let p = super::inspect(source).map_err(|e| e.render("input", source))?;
    let i = p
        .input
        .goals
        .iter()
        .position(|g| g.path == name)
        .ok_or("unknown open goal")?;
    let started = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    let found = generate_body(
        &p,
        i,
        client,
        started,
        &cancel,
        &mut super::propose::Audit::default(),
        ReplyFormat::Interactive,
    )?;
    if cancel() {
        return Err("model deadline exceeded".into());
    }
    let report = format!("{} · {}\n+ {}", name, client.settings().1, found.entry.body);
    let entries = [(name.to_owned(), found.entry)].into_iter().collect();
    Ok(super::Update {
        report,
        lock: super::lock::encode(&entries)?,
        trace: vec![],
    })
}

pub(super) fn generate(
    p: &crate::checker::goals::Program<'_>,
    n: usize,
    client: &mut dyn Transport,
    time: u64,
    cancel: impl Fn() -> bool,
    audit: &mut super::propose::Audit,
) -> Result<super::propose::Found, String> {
    generate_body(p, n, client, time, cancel, audit, ReplyFormat::Strict)
}

fn generate_body(
    p: &crate::checker::goals::Program<'_>,
    n: usize,
    client: &mut dyn Transport,
    time: u64,
    cancel: impl Fn() -> bool,
    audit: &mut super::propose::Audit,
    format: ReplyFormat,
) -> Result<super::propose::Found, String> {
    let before = client.dispatched().unwrap_or_default();
    let mut remote = Remote {
        format,
        client,
        prompt: String::new(),
        calls: 0,
    };
    let mut found =
        super::propose::record(p, n, &mut remote, time, cancel, audit).map_err(|e| {
            let reason = if audit.exhausted {
                "no accepted model body"
            } else {
                &e
            };
            let sent = remote
                .client
                .dispatched()
                .map_or(remote.calls, |n| n.saturating_sub(before));
            format!("{} · {reason}", super::count(sent, "HTTP call"))
        })?;
    let (protocol, name, _) = remote.client.settings();
    found.entry.origin.proposer = protocol.name().to_owned();
    found.entry.origin.model = Some(name.into());
    found.entry.origin.prompt = remote.prompt;
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checker::goals::inspect;
    use serde_json::json;
    const SOURCE: &str = ": private ( -- i32 ) 914716 ; goal: bump ( i32 -- i32 ) \"add seven\" using: + T{ 0 ( secret ) bump -> 7 }T T{ 819431 bump -> 819438 }T T{ 10 bump -> 17 }T ;";
    #[test]
    fn protocols_share_only_public_fields() {
        let p = inspect(SOURCE).unwrap();
        let req = Request::new(&p, 0);
        let a = Protocol::Openai
            .encode(&req, "trial", 32, WireOptions::default())
            .unwrap();
        let b = Protocol::Anthropic
            .encode(&req, "trial", 32, WireOptions::default())
            .unwrap();
        let a: Value = serde_json::from_slice(&a).unwrap();
        let b: Value = serde_json::from_slice(&b).unwrap();
        assert_eq!(a["messages"][0]["content"], b["system"]);
        assert_eq!(a["messages"][1], b["messages"][0]);
        for private in ["secret", "914716", "819431", "819438", "private"] {
            assert!(!a.to_string().contains(private));
        }
        for field in ["add seven", "10 bump", "vocabulary", "if removes", "i32"] {
            assert!(a.to_string().contains(field), "{field}");
        }
    }
    #[test]
    fn proposals_must_pass_the_gate() {
        struct Stub(usize);
        impl Transport for Stub {
            fn settings(&self) -> (Protocol, &str, u32) {
                (Protocol::Openai, "test", 32)
            }
            fn send(&mut self, payload: &[u8]) -> Result<Vec<u8>, String> {
                let text = std::str::from_utf8(payload).unwrap();
                assert!(!text.contains("819431"));
                if self.0 == 1 {
                    assert!(text.contains("Examples"));
                }
                self.0 += 1;
                let body = if self.0 == 1 { "8 +" } else { "7 +" };
                Ok(
                    json!({"choices":[{"message":{"content":body},"finish_reason":"stop"}]})
                        .to_string()
                        .into_bytes(),
                )
            }
        }
        let mut client = Stub(0);
        let answer = solve(SOURCE, None, None, 0, || false, &mut client).unwrap();
        assert_eq!(client.0, 2);
        assert!(answer.report.contains("+ 7 +"));
        super::super::Solutions::open(SOURCE, Some(&answer.lock))
            .unwrap()
            .verify(SOURCE)
            .unwrap();
    }
    #[test]
    fn interactive_framing_never_accepts_multiple_lines_or_real_tool_calls() {
        for (body, tools, finish) in [
            ("```forth\n7 +\n8 +\n```", json!([]), "stop"),
            ("Here is code: `7 +`", json!([]), "stop"),
            ("7 +", json!([{"name":"other"}]), "stop"),
            ("`7 +`", json!([]), "length"),
        ] {
            let reply = json!({"choices":[{"message":{"content":body,"tool_calls":tools},"finish_reason":finish}]});
            assert!(
                Protocol::Openai
                    .decode(reply.to_string().as_bytes(), ReplyFormat::Interactive)
                    .is_err()
            );
        }
    }
    #[test]
    fn framing_is_strict() {
        for text in [
            "7 +",
            "7 +\n8 +",
            ": f 7 + ;",
            "```",
            "7 + ;",
            "\\ prose",
            "7 +\r",
            "7 +\u{0}",
        ] {
            for (provider, data) in [
                (
                    Protocol::Openai,
                    json!({"choices":[{"message":{"content":text},"finish_reason":"stop"}]}),
                ),
                (
                    Protocol::Anthropic,
                    json!({"content":[{"type":"text","text":text}],"stop_reason":"end_turn"}),
                ),
            ] {
                assert_eq!(
                    provider
                        .decode(data.to_string().as_bytes(), ReplyFormat::Strict)
                        .is_ok(),
                    text == "7 +",
                    "{text}"
                );
            }
        }
        for b in [
            b"garbage".as_slice(),
            b"{}",
            br#"{"choices":[{},{}]}"#,
            &vec![b' '; 65537],
        ] {
            assert!(Protocol::Openai.decode(b, ReplyFormat::Strict).is_err());
        }
    }
}
