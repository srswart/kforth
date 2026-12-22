use super::*;
use crate::syntax::Type;

const SITE_GROWTH: usize = 64;

// Count the entire expanded subtree before committing. Stopping the walk as
// soon as the budget is spent also bounds analysis of a diamond-shaped graph.
fn cost(words: &[Word<'_>], id: usize, budget: usize) -> Option<usize> {
    let word = &words[id];
    let mut used = 1 + word.inputs.len() + usize::from(word.output.is_some());
    if used > budget
        || !word
            .inputs
            .iter()
            .chain(&word.output)
            .all(|v| v.ty == Type::I32)
    {
        return None;
    }
    for i in &word.instructions {
        used += 1;
        if used > budget || !i.inputs.iter().chain(&i.outputs).all(|v| v.ty == Type::I32) {
            return None;
        }
        match i.op {
            Op::Call(callee) => used += cost(words, callee, budget - used)?,
            Op::Integer(_)
            | Op::Add
            | Op::Multiply
            | Op::Unary(_)
            | Op::Binary(_)
            | Op::Divide { .. }
            | Op::Within
            | Op::Depth
            | Op::Swap
            | Op::ToReturn
            | Op::FromReturn
            | Op::PeekReturn
            | Op::Dup
            | Op::Drop
            | Op::Stack(_)
            | Op::If { .. }
            | Op::Else { .. }
            | Op::Then
            | Op::Begin { .. }
            | Op::Repeat { .. }
            | Op::LoopTest { .. } => (),
            _ => return None,
        }
    }
    Some(used)
}

fn relocate<'a>(op: Op<'a>, entries: &[usize], base: usize) -> Result<Op<'a>, String> {
    let dest = |idx: usize| {
        entries
            .get(idx)
            .copied()
            .ok_or("invalid lowering branch target")
    };
    Ok(match op {
        Op::Begin { test } => Op::Begin { test: dest(test)? },
        Op::If { otherwise } => Op::If {
            otherwise: dest(otherwise)?,
        },
        Op::Else { after } => Op::Else {
            after: dest(after)?,
        },
        Op::LoopTest { after, until } => Op::LoopTest {
            after: dest(after)?,
            until,
        },
        Op::Repeat { start, first_local } => Op::Repeat {
            start: dest(start)?,
            first_local: base + first_local,
        },
        _ => op,
    })
}

fn transfer<'a>(plan: &mut Lowered<'a>, src: Value, dst: Value, span: &crate::Span) {
    plan.push(
        Instruction {
            op: Op::Dup,
            prefix_len: 0,
            inputs: vec![src],
            outputs: vec![dst],
            span: span.clone(),
        },
        None,
        0,
    );
}

#[derive(Default)]
pub(super) struct Placement {
    pub base: usize,
    pub prefix: usize,
}

pub(super) fn expand<'a>(
    plan: &mut Lowered<'a>,
    words: &[Word<'a>],
    id: usize,
    placement: Placement,
    level: Level,
    next: &mut usize,
    remaining: &mut usize,
) -> Result<(), String> {
    let word = &words[id];
    let Placement { base, prefix } = placement;
    let weights = crate::backend::charge_groups(word);
    let mut entries = Vec::with_capacity(weights.len() + 1);
    for (pc, source) in word.instructions.iter().enumerate() {
        entries.push(plan.sites.len());
        let mut inst = source.clone();
        inst.prefix_len += prefix;
        for v in inst.inputs.iter_mut().chain(&mut inst.outputs) {
            v.id += base;
        }
        if level == Level::One
            && let Op::Call(target) = inst.op
            && let Some(size) = cost(words, target, SITE_GROWTH.min(*remaining))
        {
            // Reserve this subtree once. Recursive expansions use its private allowance.
            *remaining -= size;
            let callee = &words[target];
            let child = *next;
            *next += slots(callee);
            let mut marker = inst.clone();
            omit(&mut marker);
            plan.push(marker, Some(source.op), weights[pc]);
            let local = |v: Value| Value {
                id: child + v.id,
                ..v
            };
            for (&from, &to) in inst.inputs.iter().zip(&callee.inputs) {
                transfer(plan, from, local(to), &inst.span);
            }
            let mut allowance = size;
            expand(
                plan,
                words,
                target,
                Placement {
                    base: child,
                    prefix: inst.prefix_len,
                },
                level,
                next,
                &mut allowance,
            )?;
            if let Some(v) = callee.output {
                transfer(plan, local(v), inst.outputs[0], &inst.span);
            }
        } else {
            plan.push(inst, Some(source.op), weights[pc]);
        }
    }
    entries.push(plan.sites.len());
    for (pc, source) in word.instructions.iter().enumerate() {
        let pos = entries[pc];
        plan.sites[pos].source = Some((id, pc));
        let inst = &mut plan.word.instructions[pos];
        let expected = relocate(source.op, &entries, base)?;
        if inst.op == source.op {
            inst.op = expected;
        }
        validate_site(
            source,
            inst,
            expected,
            &plan.sites[pos],
            weights[pc],
            base,
            prefix,
        )?;
    }
    Ok(())
}

// Validate against the immutable checker, including the identity of inputs
// (a type-correct value from a sibling branch still fails this comparison).
fn validate_site(
    source: &Instruction<'_>,
    inst: &Instruction<'_>,
    expected: Op<'_>,
    site: &Site<'_>,
    weight: u32,
    base: usize,
    prefix: usize,
) -> Result<(), String> {
    let same = |before: &[Value], after: &[Value]| {
        before.len() == after.len()
            && before
                .iter()
                .zip(after)
                .all(|(a, b)| a.ty == b.ty && a.id + base == b.id)
    };
    let marker = matches!(source.op, Op::Call(_))
        && inst.op == Op::Swap
        && inst.inputs.is_empty()
        && inst.outputs.is_empty();
    if source.span != inst.span
        || source.prefix_len + prefix != inst.prefix_len
        || site.original != Some(source.op)
        || site.weight != weight
        || !(marker
            || (expected == inst.op
                && same(&source.inputs, &inst.inputs)
                && same(&source.outputs, &inst.outputs)))
    {
        return Err(
            "invalid lowering: control, value, owner or source charge differs from checked site"
                .into(),
        );
    }
    Ok(())
}
