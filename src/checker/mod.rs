//! Check each definition with a fresh virtual stack and resolve calls to earlier words.

use std::collections::HashMap;

use crate::syntax::{Definition, Spanned, Token, Type};
use crate::{Diagnostic, Span};

/// Only the checker constructs modules. Backends can inspect the words in source order.
#[derive(Debug)]
pub struct CheckedModule<'a> {
    words: Vec<Word<'a>>,
}

impl<'a> CheckedModule<'a> {
    pub fn words(&self) -> &[Word<'a>] {
        &self.words
    }
}

#[derive(Debug)]
pub struct Word<'a> {
    pub name: &'a str,
    pub exported: bool,
    pub inputs: Vec<Value>,
    pub instructions: Vec<Instruction>,
    pub output: Option<Value>,
}

/// IDs are local to a definition. The inputs receive the first IDs, bottom to top.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Value {
    pub id: usize,
    pub ty: Type,
}

/// Only the stack suffix touched by an operation appears in its inputs and outputs.
#[derive(Debug)]
pub struct Instruction {
    pub op: Op,
    pub inputs: Vec<Value>,
    pub outputs: Vec<Value>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Integer(i32),
    Dup,
    Swap,
    Drop,
    Add,
    Multiply,
    /// Index into the module's word list.
    Call(usize),
}

fn builtin(name: &str) -> Option<Op> {
    match name {
        "dup" => Some(Op::Dup),
        "swap" => Some(Op::Swap),
        "drop" => Some(Op::Drop),
        "+" => Some(Op::Add),
        "*" => Some(Op::Multiply),
        _ => None,
    }
}

const STRING_WORDS: &[&str] = &["string", "clone", "append", "&", "&mut", "push", "len"];
const STRINGS_UNAVAILABLE: &str = "String operations and borrowing require Phase 3";

pub(crate) fn lower(definitions: Vec<Definition<'_>>) -> Result<CheckedModule<'_>, Diagnostic> {
    // Index names up front to distinguish unknown words from forbidden forward calls.
    let mut names = HashMap::new();
    for (index, def) in definitions.iter().enumerate() {
        let name = def.name.value;
        if builtin(name).is_some()
            || STRING_WORDS.contains(&name)
            || matches!(name, "export" | "String" | "str" | "i32")
        {
            return Err(Diagnostic::new(def.name.span.clone(), "reserved word name"));
        }
        if names.insert(name, index).is_some() {
            return Err(Diagnostic::new(
                def.name.span.clone(),
                "duplicate word definition",
            ));
        }
    }

    let mut words = Vec::with_capacity(definitions.len());
    for def in definitions {
        words.push(check_word(def, &names, &words)?);
    }
    Ok(CheckedModule { words })
}

fn check_signature(def: &Definition<'_>) -> Result<(), Diagnostic> {
    if def.name.value == "main"
        && (def.exported
            || !def.inputs.is_empty()
            || def.output.as_ref().map(|t| t.value) != Some(Type::I32))
    {
        return Err(Diagnostic::new(
            def.name.span.clone(),
            "main must be private with effect ( -- i32 )",
        ));
    }
    for ty in def.inputs.iter().chain(&def.output) {
        if ty.value != Type::I32 {
            let reason = if def.exported {
                "only i32 values can cross an export boundary"
            } else {
                STRINGS_UNAVAILABLE
            };
            return Err(Diagnostic::new(ty.span.clone(), reason));
        }
    }
    Ok(())
}

fn take_inputs(
    stack: &mut Vec<Value>,
    op: Op,
    earlier: &[Word<'_>],
    word: &str,
    span: &Span,
) -> Result<Vec<Value>, Diagnostic> {
    let arity = match op {
        Op::Integer(_) => 0,
        Op::Dup | Op::Drop => 1,
        Op::Swap | Op::Add | Op::Multiply => 2,
        Op::Call(index) => earlier[index].inputs.len(),
    };
    let Some(start) = stack.len().checked_sub(arity) else {
        return Err(Diagnostic::new(
            span.clone(),
            format!(
                "stack underflow in `{}`: need {arity}, found {}",
                word,
                stack.len()
            ),
        ));
    };
    Ok(stack.split_off(start))
}

fn check_word<'a>(
    def: Definition<'a>,
    names: &HashMap<&str, usize>,
    earlier: &[Word<'_>],
) -> Result<Word<'a>, Diagnostic> {
    check_signature(&def)?;
    let inputs: Vec<_> = def
        .inputs
        .iter()
        .enumerate()
        .map(|(id, t)| Value { id, ty: t.value })
        .collect();
    let mut stack = inputs.clone();
    let mut next_id = inputs.len();
    let mut fresh = |ty| {
        let id = next_id;
        next_id += 1;
        Value { id, ty }
    };

    let mut instructions = Vec::with_capacity(def.body.len());
    for token in def.body {
        let op = resolve(&token, names, earlier.len())?;
        let args = take_inputs(&mut stack, op, earlier, def.name.value, &token.span)?;
        // All accepted signatures and literals are i32 in Phase 1. A shuffle reuses
        // IDs, while copying or returning from a call creates a new one.
        let outputs = match op {
            Op::Integer(_) | Op::Add | Op::Multiply => vec![fresh(Type::I32)],
            Op::Dup => vec![args[0], fresh(args[0].ty)],
            Op::Swap => vec![args[1], args[0]],
            Op::Drop => vec![],
            Op::Call(index) => earlier[index]
                .output
                .map(|v| fresh(v.ty))
                .into_iter()
                .collect(),
        };
        stack.extend_from_slice(&outputs);
        instructions.push(Instruction {
            op,
            inputs: args,
            outputs,
            span: token.span,
        });
    }

    let expected = usize::from(def.output.is_some());
    if stack.len() != expected {
        return Err(Diagnostic::new(
            def.end,
            format!(
                "stack effect mismatch in `{}`: expected {expected} {} at return, found {}",
                def.name.value,
                if expected == 1 { "value" } else { "values" },
                stack.len()
            ),
        ));
    }
    Ok(Word {
        name: def.name.value,
        exported: def.exported,
        inputs,
        instructions,
        output: stack.pop(),
    })
}

fn resolve(
    token: &Spanned<Token<'_>>,
    names: &HashMap<&str, usize>,
    current: usize,
) -> Result<Op, Diagnostic> {
    let error = |reason: &str| Diagnostic::new(token.span.clone(), reason);
    let name = match token.value {
        Token::Integer(n) => return Ok(Op::Integer(n)),
        Token::Text(_) => return Err(error(STRINGS_UNAVAILABLE)),
        Token::Word(name) => name,
    };
    if let Some(op) = builtin(name) {
        return Ok(op);
    }
    if STRING_WORDS.contains(&name) {
        return Err(error(STRINGS_UNAVAILABLE));
    }
    match names.get(name).copied() {
        None => Err(error("unknown word")),
        Some(index) if index == current => Err(error("recursive calls are not supported")),
        Some(index) if index > current => {
            Err(error("forward call, define this word before using it"))
        }
        Some(index) => Ok(Op::Call(index)),
    }
}

#[cfg(test)]
mod tests;
