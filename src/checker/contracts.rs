//! Slot reads live only in private expressions. The surrounding word keeps its
//! normal data stack and return stack, sharing only the fresh-ID allocator.
use super::*;
use crate::syntax::Specification;
use assertions::{Law, Probe};

pub(super) struct Slot<'a> {
    name: Spanned<&'a str>,
    index: usize,
    value: Option<Value>,
    used: bool,
    law: bool,
}

fn reads(tokens: &[Spanned<Token<'_>>], name: &str) -> bool {
    tokens.iter().any(|t| match &t.value {
        Token::Word(w) => w.eq_ignore_ascii_case(name),
        Token::Match { arms, .. } => arms.iter().any(|arm| reads(&arm.body, name)),
        Token::If(b) => reads(&b.when_true, name) || reads(&b.when_false, name),
        Token::Loop(b) => {
            reads(&b.test, name) || b.while_body.as_ref().is_some_and(|w| reads(&w.value, name))
        }
        _ => false,
    })
}

impl<'a> Body<'a, '_> {
    fn bind(
        &mut self,
        spec: &Specification<'a>,
        inputs: &[Value],
        law: bool,
    ) -> Result<(), Diagnostic> {
        for (index, name) in &spec.slots {
            if self
                .slots
                .iter()
                .any(|s| s.name.value.eq_ignore_ascii_case(name.value))
            {
                return Err(Diagnostic::new(name.span.clone(), "duplicate slot name"));
            }
            if builtin(name.value).is_some() || self.names.get(name.value, &name.span)?.is_some() {
                return Err(Diagnostic::new(
                    name.span.clone(),
                    "slot would shadow a word",
                ));
            }
            self.slots.push(Slot {
                name: name.clone(),
                index: *index,
                value: inputs.get(*index).copied(),
                used: false,
                law,
            });
        }
        Ok(())
    }

    fn used(&self) -> Result<(), Diagnostic> {
        if let Some(s) = self.slots.iter().find(|s| !s.used) {
            return Err(Diagnostic::new(s.name.span.clone(), "unused slot name"));
        }
        Ok(())
    }

    pub(super) fn read_slot(
        &mut self,
        token: &Spanned<Token<'a>>,
        state: &mut State,
    ) -> Result<bool, Diagnostic> {
        let Token::Word(name) = token.value else {
            return Ok(false);
        };
        let Some(slot) = self
            .slots
            .iter_mut()
            .find(|s| s.name.value.eq_ignore_ascii_case(name))
        else {
            return Ok(false);
        };
        let value = slot.value.ok_or_else(|| {
            Diagnostic::new(
                token.span.clone(),
                "result unavailable here, only entry integers survive the body",
            )
        })?;
        slot.used = true;
        let op = if slot.law || value.ty == Type::I32 {
            Op::Dup
        } else {
            Op::Borrow
        };
        let pos = state.stack.len();
        state.stack.push(value);
        self.apply(op, &token.span, state)?;
        state.stack.remove(pos);
        // Reuse the normal loan and copy checks, then expose just the new slot.
        let read = self.instructions.last_mut().unwrap();
        read.op = Op::ReadSlot {
            borrow: op == Op::Borrow,
            snapshot: false,
        };
        read.outputs.remove(0);
        Ok(true)
    }

    fn predicate(&mut self, body: &[Spanned<Token<'a>>], end: &Span) -> Result<Value, Diagnostic> {
        let mut state = State {
            stack: vec![],
            saved: vec![],
            loans: Default::default(),
        };
        self.block(body, &mut state)?;
        state.loans.finish(end)?;
        if !state.saved.is_empty()
            || !matches!(state.stack.as_slice(), [Value { ty: Type::I32, .. }])
        {
            return Err(Diagnostic::new(
                end.clone(),
                "expected one i32 flag and an empty return stack",
            ));
        }
        Ok(state.stack[0])
    }

    pub(super) fn contracted(
        &mut self,
        spec: &Specification<'a>,
        body: &[Spanned<Token<'a>>],
        state: &mut State,
    ) -> Result<(), Diagnostic> {
        self.bind(spec, &state.stack, false)?;
        let arity = state.stack.len();
        let mut post = None;
        for clause in &spec.clauses {
            if clause.opener.value.eq_ignore_ascii_case("ensures{") {
                post = Some(clause);
                // A loop back edge may replace even an integer input slot.
                for slot in &mut self.slots {
                    slot.value = slot
                        .value
                        .filter(|v| v.ty == Type::I32 && reads(&clause.body, slot.name.value))
                        .map(|v| {
                            let copy = Value {
                                id: self.next_id,
                                ty: v.ty,
                            };
                            self.next_id += 1;
                            self.instructions.push(Instruction {
                                op: Op::ReadSlot {
                                    borrow: false,
                                    snapshot: true,
                                },
                                inputs: vec![v],
                                outputs: vec![copy],
                                prefix_len: 0,
                                span: slot.name.span.clone(),
                            });
                            copy
                        });
                }
            } else {
                self.clause(clause)?;
            }
        }
        let slots = std::mem::take(&mut self.slots);
        if let Some(output) = spec.assumed {
            state.stack.clear();
            if let Some(ty) = output {
                state.stack.push(Value {
                    id: self.next_id,
                    ty,
                });
                self.next_id += 1;
            }
        } else {
            self.block(body, state)?;
        }
        self.slots = slots;
        if let Some(post) = post {
            for slot in &mut self.slots {
                if slot.index == arity {
                    slot.value = state
                        .stack
                        .last()
                        .copied()
                        .filter(|v| v.ty == Type::I32 || v.ty.resource().is_some());
                }
            }
            self.clause(post)?;
        }
        self.used()
    }

    fn clause(&mut self, c: &crate::syntax::Clause<'a>) -> Result<(), Diagnostic> {
        self.instructions.push(Instruction {
            op: Op::ContractStart,
            inputs: vec![],
            outputs: vec![],
            prefix_len: 0,
            span: c.opener.span.clone(),
        });
        let start = self.instructions.len();
        let value = self.predicate(&c.body, &c.end)?;
        pure(
            &self.instructions[start..],
            self.earlier,
            self.budget.as_deref(),
        )?;
        self.instructions.push(Instruction {
            op: Op::ContractCheck {
                post: c.opener.value.eq_ignore_ascii_case("ensures{"),
            },
            inputs: vec![value],
            outputs: vec![],
            prefix_len: 0,
            span: c.opener.span.clone(),
        });
        Ok(())
    }

    // The portable harness receives a flat integer tuple. Materialize nested
    // records through their checked constructors inside each fresh probe.
    fn generate(
        &mut self,
        ty: Type,
        span: &Span,
        state: &mut State,
        fields: &mut Vec<Value>,
    ) -> Result<(), Diagnostic> {
        match ty {
            Type::I32 => {
                let field = Value {
                    id: fields.len(),
                    ty: Type::I32,
                };
                fields.push(field);
                state.stack.push(field);
                Ok(())
            }
            Type::Record(r) if ty.is_copy() => {
                let id = self
                    .earlier
                    .iter()
                    .position(|w| {
                        matches!(w.origin, Origin::Record(_))
                            && w.output.unwrap().ty == Type::Record(r)
                    })
                    .ok_or_else(|| {
                        Diagnostic::new(
                            span.clone(),
                            "law inputs must be i32 or records of integers",
                        )
                    })?;
                for v in &self.earlier[id].inputs {
                    self.generate(v.ty, span, state, fields)?;
                }
                self.apply(Op::Call(id), span, state)
            }
            _ => Err(Diagnostic::new(
                span.clone(),
                "law inputs must be i32 or records of integers",
            )),
        }
    }
}

impl<'a> CheckedModule<'a> {
    pub(super) fn check_laws(
        &mut self,
        laws: Vec<Definition<'a>>,
        names: &Names,
        budget: &mut dictionary::Budget<'a>,
        seen: &mut HashSet<String>,
    ) -> Result<(), Diagnostic> {
        for def in laws {
            let name = names.scopes.path(&def.name);
            if !seen.insert(name.to_ascii_lowercase()) {
                return Err(Diagnostic::new(def.name.span, "duplicate test or law name"));
            }
            if def.output.as_ref().map(|s| s.value) != Some(Type::I32)
                || def
                    .spec
                    .slots
                    .iter()
                    .map(|(i, _)| *i)
                    .ne(0..def.inputs.len())
            {
                return Err(Diagnostic::new(
                    def.name.span,
                    "laws require named inputs and one anonymous i32 flag",
                ));
            }
            fn leaves(ty: Type, words: &[Word<'_>]) -> usize {
                if !matches!(ty, Type::Record(_)) {
                    return 1;
                }
                let Some(record) = words
                    .iter()
                    .find(|w| matches!(w.origin, Origin::Record(_)) && w.output.unwrap().ty == ty)
                else {
                    // generate reports the unsupported input at its source span.
                    return 1;
                };
                record.inputs.iter().map(|v| leaves(v.ty, words)).sum()
            }
            let width = def
                .inputs
                .iter()
                .map(|t| leaves(t.value, &self.words))
                .sum::<usize>();
            if width > 1000 {
                return Err(Diagnostic::new(
                    def.name.span,
                    "law exceeds 1000 generated fields",
                ));
            }
            let mut checker = Body {
                template: None,
                prompt: false,
                budget: Some(budget),
                name: &name,
                names,
                earlier: &self.words,
                next_id: width,
                instructions: vec![],
                slots: vec![],
            };
            let mut inputs = State {
                stack: vec![],
                saved: vec![],
                loans: Default::default(),
            };
            let mut fields = vec![];
            for t in &def.inputs {
                checker.generate(t.value, &t.span, &mut inputs, &mut fields)?;
            }
            checker.bind(&def.spec, &inputs.stack, true)?;
            let setup = checker.instructions.clone();
            let mut probe = |body: &[Spanned<Token<'a>>], end: &Span, assumption: bool| {
                checker.instructions = setup.clone();
                checker.next_id = width + setup.len();
                let flag = checker.predicate(body, end)?;
                if assumption {
                    pure(
                        &checker.instructions,
                        &self.words,
                        checker.budget.as_deref(),
                    )?;
                }
                workers::validate(
                    &checker.instructions,
                    &self.words,
                    checker.budget.as_deref(),
                    false,
                )?;
                let id = self.suite.probes.len();
                self.suite.probes.push(Probe {
                    instructions: std::mem::take(&mut checker.instructions),
                    outputs: vec![flag],
                    fields: fields.clone(),
                });
                Ok::<_, Diagnostic>(id)
            };
            let assumption = def
                .spec
                .clauses
                .first()
                .map(|c| probe(&c.body, &c.end, true))
                .transpose()?;
            let body = probe(&def.body, &def.end, false)?;
            checker.used()?;
            self.suite.laws.push(Law {
                name,
                span: def.name.span,
                assumption,
                body,
                width: fields.len(),
            });
        }
        Ok(())
    }
}

// Worker safety alone permits private mutation. Even that is excluded here.
// Unknown operations, including new crate bindings, require a separate review.
pub(super) fn pure(
    code: &[Instruction<'_>],
    words: &[Word<'_>],
    budget: Option<&dictionary::Budget<'_>>,
) -> Result<(), Diagnostic> {
    let mut pending = vec![code];
    let mut visited = HashSet::new();
    while let Some(body) = pending.pop() {
        let mut targets = workers::targets(body, Op::Execute, &[])?;
        for i in body {
            match i.op {
                Op::Call(id) => targets.push(id),
                op if reviewed(op) => {}
                _ => {
                    return Err(Diagnostic::new(
                        i.span.clone(),
                        format!("impure or unreviewed operation in predicate: {:?}", i.op),
                    ));
                }
            }
        }
        for id in targets {
            if visited.insert(id) {
                pending.push(&callee(id, words, budget).instructions);
            }
        }
    }
    Ok(())
}

pub(super) fn reviewed(op: Op<'_>) -> bool {
    match op {
        Op::Binding(b)
            if matches!(
                b.op,
                Operation::Crc32
                    | Operation::Image(ImageOp::Width | ImageOp::Height | ImageOp::Red)
            ) =>
        {
            true
        }
        Op::Sequence {
            method:
                SequenceOp::At
                | SequenceOp::Find
                | SequenceOp::Has
                | SequenceOp::Get
                | SequenceOp::Capacity
                | SequenceOp::KeyAt,
            ..
        }
        | Op::Variant { .. }
        | Op::VariantTag { .. }
        | Op::VariantPayload { .. }
        | Op::Pack
        | Op::Field { .. }
        | Op::SequenceLen
        | Op::BufferLen
        | Op::ByteSpan
        | Op::ReadByte
        | Op::Utf8Bytes
        | Op::Utf8Byte
        | Op::Utf8Prefix
        | Op::Quote(_)
        | Op::Execute
        | Op::Integer(_)
        | Op::Text(_)
        | Op::MakeString
        | Op::Borrow
        | Op::Len
        | Op::Dup
        | Op::Swap
        | Op::ToReturn
        | Op::FromReturn
        | Op::PeekReturn
        | Op::Stack(_)
        | Op::ContractStart
        | Op::ReadSlot { .. }
        | Op::ContractCheck { .. }
        | Op::Drop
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
        | Op::Repeat { .. }
        | Op::LoopTest { .. } => true,
        _ => false,
    }
}
