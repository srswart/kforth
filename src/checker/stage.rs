//! Staging is isolated from the caller's stack and store. Both caches belong
//! to the immutable source prefix of one dictionary, before library relocation.
use super::{
    Diagnostic, HashMap, HashSet, Instruction, Op, Origin, Spanned, Type, Word, check_body,
};
use crate::syntax::Parameter;

#[derive(Clone)]
pub(crate) struct Captures {
    values: HashMap<usize, Vec<i32>>,
    pure: HashSet<usize>,
    remaining: usize,
}

impl Default for Captures {
    fn default() -> Self {
        Self {
            values: HashMap::new(),
            pure: HashSet::new(),
            remaining: 4096,
        }
    }
}

impl Captures {
    pub(super) fn resolve(
        &mut self,
        argument: &Spanned<Parameter<'_>>,
        expected: usize,
        names: &super::Names,
        words: &[Word<'_>],
    ) -> Result<Vec<i32>, Diagnostic> {
        let mismatch = || {
            Diagnostic::new(
                argument.span.clone(),
                if expected == 1 {
                    "staged expression must leave exactly one i32".to_owned()
                } else {
                    format!("expected {expected} i32 captures in declaration order")
                },
            )
        };
        let body = match &argument.value {
            Parameter::Literal(n) if expected == 1 => return Ok(vec![*n]),
            Parameter::Literal(_) => return Err(mismatch()),
            Parameter::Staged(body) => body,
        };
        if let Some(value) = self.values.get(&argument.span.start) {
            return Ok(value.clone());
        }
        let (code, results) = check_body(
            "staged expression",
            &[],
            body,
            &argument.span,
            names,
            words,
            None,
        )?;
        self.validate(&code, words)?;
        if results.len() != expected || results.iter().any(|v| v.ty != Type::I32) {
            return Err(mismatch());
        }
        let value = crate::runtime::staged_integers(&code, words, &results, &mut self.remaining)?;
        self.values.insert(argument.span.start, value.clone());
        Ok(value)
    }

    // Check both arms, even when the flag is a literal. A token cannot enter
    // via a signature, so following every quotation covers indirect calls.
    fn validate(&mut self, code: &[Instruction<'_>], words: &[Word<'_>]) -> Result<(), Diagnostic> {
        let mut pending = vec![code];
        while let Some(body) = pending.pop() {
            for inst in body {
                match inst.op {
                    Op::Call(id) | Op::Quote(id)
                        if words.get(id).is_some_and(|w| {
                            !matches!(w.origin, Origin::Library | Origin::Instance)
                        }) =>
                    {
                        if self.pure.insert(id) {
                            pending.push(&words[id].instructions);
                        }
                    }
                    Op::Integer(_)
                    | Op::Dup
                    | Op::Swap
                    | Op::Drop
                    | Op::Stack(_)
                    | Op::ToReturn
                    | Op::FromReturn
                    | Op::PeekReturn
                    | Op::Depth
                    | Op::Add
                    | Op::Multiply
                    | Op::Unary(_)
                    | Op::Binary(_)
                    | Op::Within
                    | Op::Divide { .. }
                    | Op::If { .. }
                    | Op::Else { .. }
                    | Op::Then
                    | Op::Begin { .. }
                    | Op::LoopTest { .. }
                    | Op::Repeat { .. }
                    | Op::ContractStart
                    | Op::ReadSlot { .. }
                    | Op::ContractCheck { .. }
                    | Op::Execute => {}
                    _ => {
                        return Err(Diagnostic::new(
                            inst.span.clone(),
                            "operation not allowed at compile time",
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}
