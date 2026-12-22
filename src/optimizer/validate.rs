//! Compare data dependencies at surviving effects, loop moves and externally read slots.
//! Abstract values represent constants or the identity of a checked definition.
use super::*;
use crate::syntax::Type;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Eq, PartialEq, Debug)]
enum Atom {
    Slot(usize),
    Literal(i32),
    Definition(usize, usize),
}

struct State<'a> {
    values: HashMap<usize, Atom>,
    carried: &'a HashSet<usize>,
}
impl State<'_> {
    fn read(&self, v: Value) -> Atom {
        if self.carried.contains(&v.id) {
            return Atom::Slot(v.id);
        }
        self.values.get(&v.id).copied().unwrap_or(Atom::Slot(v.id))
    }

    fn step(&mut self, i: &Instruction<'_>, pc: usize, immediate: Option<i32>) {
        let mut args: Vec<_> = i.inputs.iter().map(|v| self.read(*v)).collect();
        if let Some(n) = immediate {
            *args.last_mut().unwrap() = Atom::Literal(n);
        }
        match i.op {
            Op::Dup | Op::PeekReturn => {
                self.values.insert(i.outputs.last().unwrap().id, args[0]);
            }
            Op::Stack(rule) => {
                for (&src, dest) in rule.copy.iter().zip(&i.outputs[rule.keep.len()..]) {
                    self.values.insert(dest.id, args[src]);
                }
            }
            Op::Swap | Op::FromReturn | Op::ToReturn | Op::Drop => (),
            _ => {
                let n = args
                    .iter()
                    .map(|a| {
                        if let Atom::Literal(n) = a {
                            Some(*n)
                        } else {
                            None
                        }
                    })
                    .collect::<Option<Vec<_>>>()
                    .and_then(|a| scalar::fold(i.op, &a));
                for (k, v) in i.outputs.iter().enumerate() {
                    self.values
                        .insert(v.id, n.map_or(Atom::Definition(pc, k), Atom::Literal));
                }
            }
        }
    }
}

pub(super) fn scalar_pass(
    before: &Lowered<'_>,
    after: &Lowered<'_>,
    roots: &[Value],
) -> Result<(), String> {
    let carried: HashSet<_> = before
        .word
        .instructions
        .iter()
        .filter(|i| {
            matches!(
                i.op,
                Op::Else { .. } | Op::Then | Op::Repeat { .. } | Op::LoopTest { .. }
            )
        })
        .flat_map(|i| i.outputs.iter().map(|v| v.id))
        .collect();
    let mut old = State {
        values: HashMap::new(),
        carried: &carried,
    };
    let mut new = State {
        values: HashMap::new(),
        carried: &carried,
    };
    let err = || format!("invalid scalar lowering in {}", before.word.path);
    if before.sites.len() != after.sites.len()
        || before.word.instructions.len() != after.word.instructions.len()
    {
        return Err(err());
    }
    for (pc, (a, b)) in before
        .word
        .instructions
        .iter()
        .zip(&after.word.instructions)
        .enumerate()
    {
        let s = &before.sites[pc];
        let t = &after.sites[pc];
        if s.source != t.source
            || s.original != t.original
            || s.weight != t.weight
            || a.prefix_len != b.prefix_len
            || a.span != b.span
        {
            return Err(err());
        }
        let all_scalar = a.inputs.iter().chain(&a.outputs).all(|v| v.ty == Type::I32);
        let omitted = b.op == Op::Swap && b.inputs.is_empty() && b.outputs.is_empty() && all_scalar;
        let known: Option<Vec<_>> = a
            .inputs
            .iter()
            .map(|v| match old.read(*v) {
                Atom::Literal(n) => Some(n),
                _ => None,
            })
            .collect();
        let folded = known.and_then(|args| scalar::fold(a.op, &args));
        let literal = matches!(b.op, Op::Integer(n) if Some(n) == folded)
            && all_scalar
            && a.outputs.len() == 1
            && a.outputs == b.outputs
            && b.inputs.is_empty();
        if a.op == b.op && !omitted {
            if a.outputs != b.outputs
                || a.inputs.len() != b.inputs.len()
                || !a
                    .inputs
                    .iter()
                    .zip(&b.inputs)
                    .enumerate()
                    .all(|(k, (l, r))| {
                        let physical = t
                            .immediate
                            .filter(|_| k + 1 == b.inputs.len())
                            .map_or_else(|| new.read(*r), Atom::Literal);
                        l.ty == r.ty && (l == r || l.ty == Type::I32) && old.read(*l) == physical
                    })
            {
                return Err(format!("{} at checked byte {}", err(), a.span.start));
            }
        } else if !literal
            && !(omitted
                && (scalar::total(a.op)
                    || matches!(
                        a.op,
                        Op::Dup
                            | Op::Stack(_)
                            | Op::Drop
                            | Op::PeekReturn
                            | Op::Swap
                            | Op::ToReturn
                            | Op::FromReturn
                    )
                    || folded.is_some()))
        {
            return Err(err());
        }
        if let Some(n) = t.immediate {
            let valid = match b.op {
                Op::Binary(
                    crate::checker::Binary::LeftShift | crate::checker::Binary::RightShift,
                ) => (0..32).contains(&n),
                Op::Divide { .. } => n != 0,
                _ => false,
            };
            if !valid || a.inputs.last().map(|v| old.read(*v)) != Some(Atom::Literal(n)) {
                return Err(err());
            }
        }
        old.step(a, pc, None);
        new.step(b, pc, t.immediate);
        // Mutable homes are abstracted on read. Check the value written to
        // those homes before forgetting it, including their initial values.
        for v in &a.outputs {
            if (carried.contains(&v.id) || literal)
                && old.values.get(&v.id) != new.values.get(&v.id)
            {
                return Err(err());
            }
        }
    }
    if roots
        .iter()
        .chain(&before.word.output)
        .any(|v| old.read(*v) != new.read(*v))
    {
        return Err(err());
    }
    Ok(())
}
