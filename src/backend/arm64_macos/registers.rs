//! Emit common operations directly between allocated homes. Fixed-register
//! division and dynamic shifts keep their existing, checked scratch sequences.
use super::{Assembly, frame::saved32};
use crate::checker::{Binary, Instruction, Op, Unary};
use std::fmt::Write;

pub fn arithmetic(out: &mut Assembly, inst: &Instruction<'_>, immediate: Option<i32>) -> bool {
    let Some(dst) = inst.outputs.last().and_then(|v| out.allocation.reg(v.id)) else {
        return false;
    };
    let Some(a) = inst.inputs.first().and_then(|v| out.allocation.reg(v.id)) else {
        return false;
    };
    let pair = match inst.op {
        Op::Add => ("add", "add"),
        Op::Multiply => ("mul", "imul"),
        Op::Binary(Binary::And) => ("and", "and"),
        Op::Binary(Binary::Or) => ("orr", "or"),
        Op::Binary(Binary::Xor) => ("eor", "xor"),
        Op::Binary(Binary::Subtract) => ("sub", "sub"),
        Op::Binary(Binary::LeftShift) if immediate.is_some() => ("lsl", "shl"),
        Op::Binary(Binary::RightShift) if immediate.is_some() => ("lsr", "shr"),
        Op::Unary(Unary::Offset(n)) if n.unsigned_abs() <= 4095 => {
            if out.x86() {
                writeln!(
                    out,
                    " mov {},{}\n add {},{n}",
                    saved32(dst),
                    saved32(a),
                    saved32(dst)
                )
                .unwrap();
            } else {
                let op = if n < 0 { "sub" } else { "add" };
                writeln!(
                    out,
                    " {op} w{}, w{}, #{}",
                    19 + dst,
                    19 + a,
                    n.unsigned_abs()
                )
                .unwrap();
            }
            return true;
        }
        _ => return false,
    };
    let b = out.allocation.reg(inst.inputs[1].id);
    if immediate.is_none() && (b.is_none() || (out.x86() && b == Some(dst) && dst != a)) {
        return false;
    }
    let (arm, x86) = pair;
    if out.x86() {
        let rhs = immediate.map_or_else(|| saved32(b.unwrap()).to_owned(), |n| n.to_string());
        writeln!(
            out,
            " mov {},{}\n {x86} {},{rhs}",
            saved32(dst),
            saved32(a),
            saved32(dst)
        )
        .unwrap();
    } else {
        let rhs = immediate.map_or_else(|| format!("w{}", 19 + b.unwrap()), |n| format!("#{n}"));
        writeln!(out, " {arm} w{}, w{}, {rhs}", 19 + dst, 19 + a).unwrap();
    }
    true
}

pub fn copy(out: &mut Assembly, src: usize, dst: usize) {
    match (out.allocation.reg(src), out.allocation.reg(dst)) {
        (Some(a), Some(b)) if out.x86() => {
            writeln!(out, " mov {},{}", saved32(b), saved32(a)).unwrap()
        }
        (Some(a), Some(b)) => writeln!(out, " mov w{}, w{}", 19 + b, 19 + a).unwrap(),
        _ => {
            super::load(out, 9, src);
            super::store(out, 9, dst);
        }
    }
}
