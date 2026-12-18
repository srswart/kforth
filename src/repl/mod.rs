//! Stateful interactive checking and execution for both the CLI and WebAssembly.
use crate::{
    bindings::IMAGES,
    checker::{self, BUILTINS},
    runtime::{self, Value},
    syntax::{self, Type},
};
use std::fmt::Write;

pub const MAX_INPUT: usize = 64 * 1024;
const HELP: &str = "Enter expressions or define a word with : square ( i32 -- i32 ) dup * ;\n.s   Show the stack\nwords   List words\nsee NAME   Inspect a word\nclear   Empty the stack\nreset   Start over\nhelp   Show commands";

#[derive(Default)]
pub struct Session {
    definitions: String,
    words: Vec<WordInfo>,
    stack: Vec<Value>,
    pending: String,
}

#[derive(Clone)]
pub struct WordInfo {
    pub name: String,
    pub effect: String,
    pub detail: String,
    pub user: bool,
}

impl Session {
    /// Bottom to top. Text values include quotes so empty strings remain visible.
    pub fn stack(&self) -> impl Iterator<Item = (Type, String)> {
        self.stack.iter().map(|v| {
            (
                v.ty(),
                match v {
                    Value::Int(n) => n.to_string(),
                    Value::Text(s) => format!("{s:?}"),
                    Value::Owned(s) => format!("{s:?}"),
                    Value::Image(img) => format!("Image({}×{}, RGBA8)", img.width(), img.height()),
                    Value::Reference(_) => unreachable!(),
                },
            )
        })
    }

    fn display(&self) -> String {
        let mut text = String::from("[");
        for (i, (ty, v)) in self.stack().enumerate() {
            if i > 0 {
                text.push(',');
            }
            if ty == Type::String {
                write!(text, " String({v})").unwrap();
            } else {
                write!(text, " {v}").unwrap();
            }
        }
        text.push_str(" ]");
        text
    }

    pub fn words(&self) -> impl Iterator<Item = WordInfo> {
        self.words
            .iter()
            .cloned()
            .chain(BUILTINS.iter().map(|&(name, effect, detail, _)| WordInfo {
                name: name.into(),
                effect: effect.into(),
                detail: detail.into(),
                user: false,
            }))
            .chain(IMAGES.iter().map(|b| WordInfo {
                name: b.name.into(),
                effect: b.effect(),
                detail: b.help.into(),
                user: false,
            }))
    }

    pub fn continuing(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Accumulate a definition until the parser sees the terminating delimiter.
    pub fn feed(&mut self, line: &str) -> Result<Option<String>, String> {
        if line.trim() == "reset" {
            self.pending.clear();
        }
        let mut input = std::mem::take(&mut self.pending);
        if input.len() + line.len() > MAX_INPUT {
            return Err("input exceeds 64 KiB".into());
        }
        input.push_str(line);
        if let Err(e) = syntax::parse_input(&input, true)
            && e.span.start == input.len()
            && input.len() < MAX_INPUT
        {
            input.push('\n');
            self.pending = input;
            return Ok(None);
        }
        self.submit(&input).map(Some)
    }

    /// Execute a complete submission, with commands recognized on their own lines.
    pub fn submit(&mut self, input: &str) -> Result<String, String> {
        if input.len() > MAX_INPUT {
            return Err("input exceeds 64 KiB".into());
        }
        match input.trim() {
            "help" => Ok(HELP.into()),
            ".s" | "" => Ok(self.display()),
            "clear" => {
                self.stack.clear();
                Ok(self.display())
            }
            "reset" => {
                *self = Self::default();
                Ok("Session reset".into())
            }
            "words" => Ok(self.words().map(|w| w.name).collect::<Vec<_>>().join(" ")),
            text if text.split_whitespace().next() == Some("see") => {
                let mut parts = text.split_whitespace().skip(1);
                let name = parts.next().ok_or("usage: see NAME")?;
                if parts.next().is_some() {
                    return Err("usage: see NAME".into());
                }
                let word = self
                    .words()
                    .find(|w| w.name == name)
                    .ok_or("unknown word")?;
                if word.user {
                    Ok(word.detail)
                } else {
                    Ok(format!(
                        "{} ( {} )  {}",
                        word.name, word.effect, word.detail
                    ))
                }
            }
            _ => self.evaluate(input, false),
        }
    }

    /// Replace the session only after the whole editor program succeeds.
    /// A definitions-only program with a main word runs that word once.
    pub fn run(&mut self, source: &str) -> Result<String, String> {
        let mut fresh = Self::default();
        let result = fresh.evaluate(source, true)?;
        *self = fresh;
        Ok(result)
    }

    fn evaluate(&mut self, input: &str, program: bool) -> Result<String, String> {
        if input.len() > MAX_INPUT {
            return Err("input exceeds 64 KiB".into());
        }
        // Retain only definitions. Rechecking their source keeps borrowed IR local
        // to this invocation and never replays an earlier stack operation.
        let prefix = self.definitions.len();
        let source = format!("{}{input}", self.definitions);
        let types: Vec<_> = self.stack.iter().map(Value::ty).collect();
        let checked = checker::submission(&source, &types).map_err(|mut e| {
            e.span = e.span.start - prefix..e.span.end - prefix;
            e.borrow_span = e.borrow_span.map(|s| s.start - prefix..s.end - prefix);
            e.render(if program { "editor" } else { "input" }, input)
        })?;
        let end = checked.definition_ends.last().copied().unwrap_or(0);
        if end >= MAX_INPUT {
            return Err("dictionary exceeds 64 KiB".into());
        }
        if checked.outputs.len() > 1024 {
            return Err("stack exceeds 1024 values".into());
        }
        let stack = runtime::execute(&checked, &self.stack)?;
        if stack.iter().map(Value::text_bytes).sum::<usize>() > 1024 * 1024 {
            return Err("stack text exceeds 1 MiB".into());
        }

        let mut start = prefix;
        for (word, &stop) in checked
            .module
            .words()
            .iter()
            .zip(&checked.definition_ends)
            .skip(self.words.len())
        {
            let definition = source[start..stop].trim();
            // Both delimiters were verified by the parser before the word body.
            let effect = definition
                .split_once('(')
                .unwrap()
                .1
                .split_once(')')
                .unwrap()
                .0
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            self.words.push(WordInfo {
                name: word.name.into(),
                effect,
                detail: definition.into(),
                user: true,
            });
            start = stop;
        }
        self.stack = stack;
        if end > prefix {
            self.definitions = source[..end].to_string();
            self.definitions.push('\n');
        }
        if checked.instructions.is_empty() {
            if program && self.words.iter().any(|w| w.name == "main") {
                return self.evaluate("main", false);
            }
            return Ok("ok".into());
        }
        Ok(self.display())
    }
}
