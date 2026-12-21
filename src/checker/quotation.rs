//! Only the code between braces runs later. Each integer group has its own
//! staged stack and source offset, so a quotation cannot become a numeric ID.
use super::dictionary::{Budget, Template};
use super::{Captured, Captures, Diagnostic, Op, Origin, Spanned, Word, check_word};
use crate::syntax::{Definition, Form, Parameter, Token};

pub(super) fn count(def: &Definition<'_>) -> usize {
    if let Form::Make {
        argument: Spanned {
            value: Parameter::Staged(body),
            ..
        },
        ..
    } = &def.form
    {
        body.iter()
            .filter(|t| matches!(t.value, Token::Fragment(_)))
            .count()
    } else {
        0
    }
}

pub(super) struct Bound<'a> {
    pub values: Vec<(&'a str, Captured)>,
    pub ops: Vec<Op<'a>>,
    pub helpers: Vec<Word<'a>>,
}

pub(super) fn bind<'a>(
    spec: &Template<'a>,
    argument: Spanned<Parameter<'a>>,
    names: &super::Names,
    words: &[Word<'a>],
    captures: &mut Captures,
    budget: &mut Budget<'a>,
) -> Result<Bound<'a>, Diagnostic> {
    let mut bound = Bound {
        values: vec![],
        ops: vec![],
        helpers: vec![],
    };
    let slots = &spec.slots;
    if slots.iter().all(|c| c.code.is_none()) {
        let ns = captures.resolve(&argument, slots.len().max(1), names, words)?;
        for (i, n) in ns.into_iter().enumerate() {
            bound.values.push((
                slots.get(i).map_or("", |s| s.name.value),
                Captured::Integer(n),
            ));
            bound.ops.push(Op::Integer(n));
        }
        return Ok(bound);
    }
    let Parameter::Staged(body) = argument.value else {
        return Err(Diagnostic::new(
            argument.span,
            "expected a bracketed quotation",
        ));
    };
    let mut parts = body.into_iter().peekable();
    while bound.ops.len() < slots.len() {
        let id = bound.ops.len();
        let slot = &slots[id];
        if let Some(effect) = &slot.code {
            let Some(Spanned {
                value: Token::Fragment(body),
                span,
            }) = parts.next()
            else {
                return Err(Diagnostic::new(
                    argument.span,
                    format!("expected quotation for `{}`", slot.name.value),
                ));
            };
            let def = Definition {
                spec: Default::default(),
                name: Spanned {
                    value: "{ quotation }",
                    span: span.clone(),
                },
                form: Form::Plain,
                exported: false,
                declaration: None,
                inputs: effect.inputs.clone(),
                output: effect.output.clone(),
                body,
                end: span.end - 1..span.end,
            };
            let mut helper = check_word(def, names, words, budget)?;
            helper.origin = Origin::Quotation;
            budget.charge(helper.instructions.len(), &span)?;
            bound.values.push((slot.name.value, Captured::Code(span)));
            // The generated word comes first, then its private helpers.
            bound
                .ops
                .push(Op::Call(words.len() + 1 + bound.helpers.len()));
            bound.helpers.push(helper);
        } else {
            let group = slots[id..].iter().take_while(|c| c.code.is_none()).count();
            let mut code = Vec::new();
            while let Some(t) = parts.next_if(|t| !matches!(t.value, Token::Fragment(_))) {
                code.push(t);
            }
            let Some(first) = code.first() else {
                return Err(Diagnostic::new(
                    argument.span,
                    "expected staged integer before or after quotation",
                ));
            };
            let chunk = Spanned {
                span: first.span.start..code.last().unwrap().span.end,
                value: Parameter::Staged(code),
            };
            for n in captures.resolve(&chunk, group, names, words)? {
                bound
                    .values
                    .push((slots[bound.ops.len()].name.value, Captured::Integer(n)));
                bound.ops.push(Op::Integer(n));
            }
        }
    }
    if let Some(extra) = parts.next() {
        return Err(Diagnostic::new(extra.span, "extra template argument"));
    }
    Ok(bound)
}
