//! Execute the same checked value IDs that the Rust backend lowers to locals.
use crate::{
    checker::{Instruction, Op, Submission, Word},
    syntax::Type,
};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Int(i32),
    Text(Rc<str>),
    Owned(Rc<String>),
    // Local slot in the current frame. The checker forbids escape into a call or result.
    Reference(usize),
}

impl Value {
    pub fn ty(&self) -> Type {
        match self {
            Self::Int(_) => Type::I32,
            Self::Text(_) => Type::Str,
            Self::Owned(_) => Type::String,
            Self::Reference(_) => unreachable!("references are local"),
        }
    }

    pub fn text_bytes(&self) -> usize {
        match self {
            Self::Text(s) => s.len(),
            Self::Owned(s) => s.len(),
            _ => 0,
        }
    }
}

pub(crate) fn execute(
    program: &Submission<'_>,
    stack: &[Value],
) -> Result<Vec<Value>, &'static str> {
    let mut machine = Machine {
        words: program.module.words(),
        steps: 100_000,
        bytes: 4 * 1024 * 1024,
    };
    let mut frame = stack.iter().cloned().map(Some).collect();
    machine.run(&program.instructions, &mut frame, 0)?;
    Ok(program
        .outputs
        .iter()
        .map(|v| frame[v.id].take().unwrap())
        .collect())
}

type Frame = Vec<Option<Value>>;

struct Machine<'a> {
    words: &'a [Word<'a>],
    steps: usize,
    bytes: usize,
}

impl Machine<'_> {
    fn charge(&mut self, bytes: usize) -> Result<(), &'static str> {
        self.bytes = self
            .bytes
            .checked_sub(bytes)
            .ok_or("text budget exceeded")?;
        Ok(())
    }

    fn run(
        &mut self,
        code: &[Instruction<'_>],
        slots: &mut Frame,
        depth: usize,
    ) -> Result<(), &'static str> {
        use Value::*;
        if depth > 64 {
            return Err("call depth exceeded");
        }
        for inst in code {
            self.steps = self
                .steps
                .checked_sub(1)
                .ok_or("instruction budget exceeded")?;
            let id = |n: usize| inst.inputs[n].id;
            let get = |n| slots[id(n)].as_ref().unwrap();
            let value = match inst.op {
                Op::Image(_) => return Err("image execution is unavailable"),
                Op::Integer(n) => Int(n),
                Op::Text(s) => {
                    self.charge(s.len())?;
                    Text(s.into())
                }
                Op::Dup => get(0).clone(),
                Op::Swap => continue,
                Op::Drop => {
                    slots[id(0)].take();
                    continue;
                }
                Op::Add | Op::Multiply => {
                    let (Int(a), Int(b)) = (get(0), get(1)) else {
                        unreachable!()
                    };
                    Int(if inst.op == Op::Add {
                        a.wrapping_add(*b)
                    } else {
                        a.wrapping_mul(*b)
                    })
                }
                Op::MakeString => {
                    let Text(s) = get(0) else { unreachable!() };
                    self.charge(s.len())?;
                    Owned(Rc::new(s.to_string()))
                }
                Op::Clone => {
                    let Owned(s) = get(0) else { unreachable!() };
                    self.charge(s.len())?;
                    Owned(Rc::new(s.as_ref().clone()))
                }
                Op::Borrow | Op::BorrowMut => Reference(id(0)),
                Op::Len => {
                    let Reference(owner) = get(0) else {
                        unreachable!()
                    };
                    let Owned(s) = slots[*owner].as_ref().unwrap() else {
                        unreachable!()
                    };
                    Int(i32::try_from(s.len()).map_err(|_| "string length exceeds i32")?)
                }
                Op::Push | Op::Append => {
                    let owner = match get(0) {
                        Reference(i) => *i,
                        _ => id(0),
                    };
                    let Text(s) = slots[id(1)].take().unwrap() else {
                        unreachable!()
                    };
                    let Some(Owned(text)) = &mut slots[owner] else {
                        unreachable!()
                    };
                    // Detach a previous session snapshot only on the first write.
                    let copy = if Rc::strong_count(text) > 1 {
                        text.len()
                    } else {
                        0
                    };
                    self.charge(copy + s.len())?;
                    Rc::make_mut(text).push_str(&s);
                    if inst.op == Op::Push {
                        continue;
                    }
                    slots[owner].take().unwrap()
                }
                Op::Call(index) => {
                    let word = &self.words[index];
                    let mut args = inst.inputs.iter().map(|v| slots[v.id].take()).collect();
                    self.run(&word.instructions, &mut args, depth + 1)?;
                    let Some(result) = word.output else { continue };
                    args[result.id].take().unwrap()
                }
            };
            debug_assert_eq!(slots.len(), inst.outputs.last().unwrap().id);
            slots.push(Some(value));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
