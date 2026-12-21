//! Declarations and untrusted bodies have different entry points.
use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Goal<'a> {
    pub index: usize,
    pub path: String,
    pub start: Span,
    pub signature: Span,
    pub intent: Option<Spanned<&'a str>>,
    pub using: Vec<Spanned<&'a str>>,
    pub loops: Option<Span>,
    pub cases: Vec<assertions::Assertion<'a>>,
}

impl<'a> Parser<'a> {
    pub(super) fn goal(
        &mut self,
        start: Span,
        records: &Records,
        index: usize,
        interactive: bool,
    ) -> Result<(Goal<'a>, Definition<'a>), Diagnostic> {
        let name = self.name()?;
        let open = self.next_token(false)?;
        let at = open.span.start;
        open.expect("(")?;
        let mut spec = Specification::default();
        let Effect { inputs, output } = self.typed_effect(records, &mut spec)?;
        let mut g = Goal {
            index,
            path: records.names.path(&name).to_ascii_lowercase(),
            start,
            signature: at..self.offset,
            intent: None,
            using: vec![],
            loops: None,
            cases: vec![],
        };
        let mut t = self.next()?;
        if let Some(intent) = super::literal(t.value) {
            g.intent = Some(Spanned {
                span: t.span,
                value: intent,
            });
            t = self.next()?;
        }
        loop {
            match t.value.to_ascii_lowercase().as_str() {
                "using:" if g.using.is_empty() => {
                    t = self.next()?;
                    while reference(t.value)
                        && !contracts::reserved(t.value)
                        && !assertions::reserved(t.value)
                    {
                        g.using.push(t);
                        t = self.next()?;
                    }
                    if g.using.is_empty() {
                        return Err(Diagnostic::new(t.span, "expected words after using:"));
                    }
                }
                "loops:" if g.loops.is_none() => {
                    let flag = self.next()?;
                    if !flag.value.eq_ignore_ascii_case("allow") {
                        return Err(Diagnostic::new(flag.span, "expected loops: allow"));
                    }
                    g.loops = Some(t.span.start..flag.span.end);
                    t = self.next()?;
                }
                _ => break,
            }
        }
        self.offset = t.span.start;
        self.clauses(&mut spec, false, interactive)?;
        let end = loop {
            let t = self.next()?;
            if t.value == ";" {
                break t.span;
            }
            if !t.value.eq_ignore_ascii_case("T{") {
                return Err(Diagnostic::new(
                    t.span,
                    "expected a goal assertion or `;`, no duplicate options or body",
                ));
            }
            g.cases.push(self.assertion(t, interactive)?);
        };
        Ok((
            g,
            Definition {
                spec,
                form: Form::Plain,
                declaration: None,
                exported: false,
                name,
                inputs,
                output,
                body: vec![],
                end,
            },
        ))
    }
}

pub(crate) fn body(source: &str) -> Result<Vec<Spanned<Token<'_>>>, Diagnostic> {
    if source.len() > 2048 || source.contains(['\n', '\r']) {
        return Err(Diagnostic::new(
            0..0,
            "expected a single body line up to 2048 bytes",
        ));
    }
    let mut parser = Parser { source, offset: 0 };
    let mut parts = vec![];
    loop {
        let before = parser.offset;
        let token = parser.next_token(false)?;
        if !source[before..token.span.start].trim().is_empty() {
            return Err(Diagnostic::new(
                before..token.span.start,
                "comments are not candidate words",
            ));
        }
        if token.value.is_empty() {
            return Ok(parts);
        }
        parts.push(parser.instruction(token, 0)?);
    }
}

pub(crate) fn lexemes(source: &str) -> Result<Vec<Spanned<&str>>, Diagnostic> {
    let mut p = Parser { source, offset: 0 };
    let mut out = vec![];
    loop {
        let rest = source[p.offset..].trim_start();
        let t = p.scan(rest, source.len() - rest.len())?;
        if t.value.is_empty() {
            return Ok(out);
        }
        out.push(t);
    }
}

impl Goal<'_> {
    pub(crate) fn clauses(def: &Definition<'_>) -> impl Iterator<Item = Span> {
        def.spec
            .clauses
            .iter()
            .map(|c| c.opener.span.start..c.end.end)
    }
}

// Keep whitespace and case inside quoted text. The spelling of a
// parenthesized effect matters even though comments elsewhere do not.
pub(crate) fn canonical(text: &str) -> Vec<String> {
    let mut p = Parser {
        source: text,
        offset: 0,
    };
    let mut tokens = vec![];
    while let Ok(t) = p.next_token(false) {
        if t.value.is_empty() {
            break;
        }
        tokens.push(if super::literal(t.value).is_some() {
            t.value.to_string()
        } else {
            t.value.to_ascii_lowercase()
        });
    }
    tokens
}

// Strip comments from public snippets without changing case or string contents.
// Signatures retain their enclosing parentheses. Laws have one typed header.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn visible(source: &str, header: bool) -> String {
    let mut p = Parser { source, offset: 0 };
    let mut effect = false;
    let mut pending = header;
    let mut out = vec![];
    while let Ok(t) = p.next_token(!pending && !effect) {
        if t.value.is_empty() {
            break;
        }
        if t.value == "(" {
            pending = false;
            effect = true
        }
        if t.value == ")" {
            effect = false
        }
        out.push(t.value);
    }
    out.join(" ")
}
