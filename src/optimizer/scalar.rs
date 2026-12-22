use super::*;
use crate::{
    checker::{Binary, Division},
    runtime,
    syntax::Type,
};
use std::collections::{HashMap, HashSet};

pub(super) fn fold(op: Op<'_>, a: &[i32]) -> Option<i32> {
    Some(match op {
        Op::Integer(n) => n,
        Op::Add => a[0].wrapping_add(a[1]),
        Op::Multiply => a[0].wrapping_mul(a[1]),
        Op::Binary(op) => runtime::binary(op, a[0], a[1]).ok()?,
        Op::Unary(op) => runtime::unary(op, a[0]),
        Op::Within => -i32::from((a[0].wrapping_sub(a[1]) as u32) < a[2].wrapping_sub(a[1]) as u32),
        Op::Divide { scaled, result } if result != Division::Both => {
            let (r, q) =
                runtime::division::divide(a[0], if scaled { a[1] } else { 1 }, *a.last()?).ok()?;
            if result == Division::Remainder { r } else { q }
        }
        _ => return None,
    })
}

pub(super) fn total(op: Op<'_>) -> bool {
    matches!(
        op,
        Op::Integer(_) | Op::Add | Op::Multiply | Op::Unary(_) | Op::Depth | Op::Within
    ) || matches!(op, Op::Binary(b) if !matches!(b,Binary::LeftShift|Binary::RightShift))
}

pub(super) fn simplify(plan: &mut Lowered<'_>, roots: &[Value]) {
    let code = &mut plan.word.instructions;
    // A back edge can overwrite even a word input. A copy taken before the
    // loop must keep its old value. Join and loop slots never acquire facts.
    let mutable: HashSet<_> = code
        .iter()
        .filter(|i| {
            matches!(
                i.op,
                Op::Else { .. } | Op::Then | Op::LoopTest { .. } | Op::Repeat { .. }
            )
        })
        .flat_map(|i| i.outputs.iter().map(|v| v.id))
        .collect();
    let pinned: HashSet<_> = roots
        .iter()
        .chain(&plan.word.output)
        .map(|v| v.id)
        .collect();
    let mut aliases = HashMap::<usize, Value>::new();
    let mut facts = HashMap::<usize, i32>::new();
    for (i, site) in code.iter_mut().zip(&mut plan.sites) {
        for input in &mut i.inputs {
            if let Some(&v) = aliases.get(&input.id) {
                *input = v;
            }
        }
        if !i.inputs.iter().chain(&i.outputs).all(|v| v.ty == Type::I32) {
            continue;
        }
        let copies: Vec<_> = match i.op {
            Op::Dup | Op::PeekReturn => vec![(i.inputs[0], *i.outputs.last().unwrap())],
            Op::Stack(rule) => rule
                .copy
                .iter()
                .zip(&i.outputs[rule.keep.len()..])
                .map(|(&s, &d)| (i.inputs[s], d))
                .collect(),
            Op::Drop | Op::Swap | Op::ToReturn | Op::FromReturn => vec![],
            _ => {
                let rhs = i.inputs.last().and_then(|v| facts.get(&v.id)).copied();
                site.immediate = match i.op {
                    Op::Binary(Binary::LeftShift | Binary::RightShift) => {
                        rhs.filter(|n| (0..32).contains(n))
                    }
                    Op::Divide { .. } => rhs.filter(|n| *n != 0),
                    _ => None,
                };
                if let Some(args) = i
                    .inputs
                    .iter()
                    .map(|v| facts.get(&v.id).copied())
                    .collect::<Option<Vec<_>>>()
                    && let Some(n) = fold(i.op, &args)
                {
                    i.op = Op::Integer(n);
                    i.inputs.clear();
                    site.immediate = None;
                    let dest = i.outputs[0].id;
                    if !mutable.contains(&dest) {
                        facts.insert(dest, n);
                    }
                }
                continue;
            }
        };
        if copies.iter().all(|(s, d)| {
            !mutable.contains(&s.id) && !mutable.contains(&d.id) && !pinned.contains(&d.id)
        }) {
            for (s, d) in copies {
                aliases.insert(d.id, s);
            }
            omit(i);
        }
    }

    // Original use counts include both incoming edges, even backward edges.
    // Peel dead total definitions in reverse order without moving any charge.
    let mut uses = HashMap::<usize, usize>::new();
    for (i, site) in code.iter().zip(&plan.sites) {
        // An immediate supplies the last operand in both emitters.
        let reads = i.inputs.len() - usize::from(site.immediate.is_some());
        for v in &i.inputs[..reads] {
            *uses.entry(v.id).or_default() += 1;
        }
    }
    for i in code.iter_mut().rev() {
        if total(i.op)
            && i.outputs.iter().all(|v| {
                !pinned.contains(&v.id)
                    && !mutable.contains(&v.id)
                    && uses.get(&v.id).copied().unwrap_or_default() == 0
            })
        {
            for v in &i.inputs {
                *uses.get_mut(&v.id).unwrap() -= 1;
            }
            omit(i);
        }
    }
}
