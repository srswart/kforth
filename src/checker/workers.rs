//! An xt names an effect class. Recover targets from value flow, including
//! loop back edges, before checking the reachable dictionary.
use super::*;

pub(super) fn validate(
    code: &[Instruction<'_>],
    words: &[Word<'_>],
    budget: Option<&dictionary::Budget<'_>>,
    prompt: bool,
) -> Result<(), Diagnostic> {
    if !code.iter().any(|i| i.op == Op::Spawn) {
        return Ok(());
    }
    let prior = if prompt {
        budget.unwrap().tokens.as_slice()
    } else {
        &[]
    };
    validate_targets(targets(code, Op::Spawn, prior)?.into_iter(), words, budget)
}

pub(super) fn targets(
    code: &[Instruction<'_>],
    action: Op<'_>,
    prior: &[(usize, usize)],
) -> Result<Vec<usize>, Diagnostic> {
    let mut edges = HashMap::<usize, Vec<usize>>::new();
    let mut quotes = Vec::new();
    let mut pending = Vec::new();
    for i in code {
        let mut link = |dst: &Value, src: &Value| {
            if matches!(dst.ty, Type::Xt(_)) {
                edges.entry(dst.id).or_default().push(src.id);
            }
        };
        match i.op {
            op if op == action => pending.push(i.inputs.last().unwrap().id),
            Op::Quote(id) => quotes.push((i.outputs[0].id, id)),
            Op::Dup | Op::PeekReturn => link(i.outputs.last().unwrap(), &i.inputs[0]),
            Op::Stack(rule) => {
                for (dst, &n) in i.outputs[rule.keep.len()..].iter().zip(rule.copy) {
                    link(dst, &i.inputs[n]);
                }
            }
            Op::Else { .. } | Op::Then | Op::Repeat { .. } | Op::LoopTest { .. } => {
                let offset = usize::from(matches!(i.op, Op::LoopTest { .. }));
                for (dst, src) in i.outputs.iter().zip(&i.inputs[offset..]) {
                    link(dst, src);
                }
            }
            _ => {}
        }
    }
    quotes.extend_from_slice(prior);
    let mut reached = HashSet::new();
    let mut targets = vec![];
    while let Some(slot) = pending.pop() {
        if reached.insert(slot) {
            if let Some(children) = edges.remove(&slot) {
                pending.extend(children);
            } else if let Some((_, id)) = quotes.iter().find(|(v, _)| *v == slot) {
                targets.push(*id);
            } else {
                return Err(Diagnostic::new(
                    code.iter().find(|i| i.op == action).unwrap().span.clone(),
                    "unresolved execution token",
                ));
            }
        }
    }
    Ok(targets)
}

pub(super) fn validate_targets(
    targets: impl Iterator<Item = usize>,
    words: &[Word<'_>],
    budget: Option<&dictionary::Budget<'_>>,
) -> Result<(), Diagnostic> {
    let mut pending: Vec<_> = targets.collect();
    let mut seen = HashSet::new();
    while let Some(id) = pending.pop() {
        if !seen.insert(id) {
            continue;
        }
        let word = callee(id, words, budget);
        for i in &word.instructions {
            match i.op {
                Op::Call(id) | Op::Quote(id) => pending.push(id),
                Op::Pack
                | Op::Field { .. }
                | Op::Integer(_)
                | Op::Text(_)
                | Op::MakeString
                | Op::Append
                | Op::Clone
                | Op::Borrow
                | Op::BorrowMut
                | Op::Push
                | Op::Utf8Byte
                | Op::Utf8Prefix
                | Op::Len
                | Op::Dup
                | Op::Swap
                | Op::ToReturn
                | Op::FromReturn
                | Op::PeekReturn
                | Op::Stack(_)
                | Op::Depth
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
                | Op::LoopTest { .. }
                | Op::Repeat { .. }
                | Op::ContractStart
                | Op::ReadSlot { .. }
                | Op::ContractCheck { .. }
                | Op::Execute => {}
                _ => {
                    return Err(Diagnostic::new(
                        i.span.clone(),
                        format!("worker cannot use {:?} in {}", i.op, word.path),
                    ));
                }
            }
        }
    }
    Ok(())
}
