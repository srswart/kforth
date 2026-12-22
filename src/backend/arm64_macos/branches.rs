//! Delay a total comparison until its sole branch consumes it. Logical charges
//! run at both original sites, even when their helpers clobber condition flags.
use super::{Assembly, load};
use crate::checker::{Binary, Comparison, Instruction, Op, Unary, Value, Word};
use std::fmt::Write;

fn condition(op: Op<'_>, truth: bool) -> Option<(&'static str, &'static str)> {
    use Comparison::*;
    Some(match op {
        Op::Unary(Unary::Zero(c)) | Op::Binary(Binary::Compare(c)) => match (c, truth) {
            (Equal, true) | (NotEqual, false) => ("eq", "e"),
            (NotEqual, true) | (Equal, false) => ("ne", "ne"),
            (Less, true) | (GreaterEqual, false) => ("lt", "l"),
            (LessEqual, true) | (Greater, false) => ("le", "le"),
            (Greater, true) | (LessEqual, false) => ("gt", "g"),
            (GreaterEqual, true) | (Less, false) => ("ge", "ge"),
        },
        Op::Binary(Binary::UnsignedLess) => {
            if truth {
                ("lo", "b")
            } else {
                ("hs", "ae")
            }
        }
        Op::Binary(Binary::UnsignedGreater) => {
            if truth {
                ("hi", "a")
            } else {
                ("ls", "be")
            }
        }
        _ => return None,
    })
}

pub fn candidates(word: &Word<'_>, results: &[Value]) -> Vec<bool> {
    let code = &word.instructions;
    let mut uses = std::collections::HashMap::<usize, usize>::new();
    let mut entries = vec![false; code.len() + 1];
    for i in code {
        for v in &i.inputs {
            *uses.entry(v.id).or_default() += 1;
        }
        let target = match i.op {
            Op::If { otherwise } => otherwise,
            Op::Repeat { start, .. } => start,
            Op::Else { after } | Op::LoopTest { after, .. } => after,
            _ => continue,
        };
        entries[target] = true;
    }
    for v in results {
        *uses.entry(v.id).or_default() += 1;
    }
    let mut fused = vec![false; code.len()];
    for (pc, pair) in code.windows(2).enumerate() {
        let (cmp, branch) = (&pair[0], &pair[1]);
        if condition(cmp.op, true).is_some()
            && matches!(branch.op, Op::If { .. } | Op::LoopTest { .. })
        {
            let flag = cmp.outputs[0];
            fused[pc] =
                !entries[pc + 1] && flag == branch.inputs[0] && uses.get(&flag.id) == Some(&1);
        }
    }
    fused
}

pub fn jump(out: &mut Assembly, cmp: &Instruction<'_>, truth: bool, label: &str) {
    load(out, 9, cmp.inputs[0].id);
    if cmp.inputs.len() == 2 {
        load(out, 10, cmp.inputs[1].id);
        out.isa(" cmp w9,w10\n", " cmp eax,r10d\n");
    } else {
        out.isa(" cmp w9,#0\n", " test eax,eax\n");
    }
    let (arm, x86) = condition(cmp.op, truth).unwrap();
    if out.x86() {
        writeln!(out, " j{x86} {label}").unwrap();
    } else {
        writeln!(out, " b.{arm} {label}").unwrap();
    }
}
