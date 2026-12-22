//! System V scalar lowering. EAX holds the first operand and the result.
use super::{
    Assembly,
    frame::{constant, load, store},
};
use crate::checker::{Binary, Comparison, Division, Instruction, Op, Unary};
use std::fmt::Write;

fn condition(cmp: Comparison) -> &'static str {
    match cmp {
        Comparison::Equal => "e",
        Comparison::NotEqual => "ne",
        Comparison::Less => "l",
        Comparison::Greater => "g",
        Comparison::LessEqual => "le",
        Comparison::GreaterEqual => "ge",
    }
}

fn flag(out: &mut Assembly, cc: &str) {
    writeln!(out, " set{cc} al\n movzx eax,al\n neg eax").unwrap();
}

fn failure(out: &mut Assembly, name: &str, site: usize, word: usize) {
    out.context();
    constant(out, 1, site as u32);
    out.call(name);
    out.jump(&format!("Lreturn{word}"));
    out.push_str("1:\n");
}

pub(super) fn lower(
    out: &mut Assembly,
    inst: &Instruction<'_>,
    word: usize,
    immediate: Option<i32>,
) {
    if let Op::Binary(op @ (Binary::LeftShift | Binary::RightShift)) = inst.op
        && let Some(count) = immediate
    {
        load(out, 9, inst.inputs[0].id);
        let mnemonic = if op == Binary::LeftShift {
            "shl"
        } else {
            "shr"
        };
        writeln!(out, " {mnemonic} eax,{count}").unwrap();
        return;
    }
    for (i, value) in inst.inputs.iter().enumerate() {
        if i + 1 == inst.inputs.len()
            && let Some(n) = immediate
        {
            constant(out, 9 + i as u8, n as u32);
        } else {
            load(out, 9 + i as u8, value.id);
        }
    }
    match inst.op {
        Op::Add => out.push_str(" add eax,r10d\n"),
        Op::Multiply => out.push_str(" imul eax,r10d\n"),
        Op::Within => out.push_str(" sub eax,r10d\n sub r11d,r10d\n cmp eax,r11d\n sbb eax,eax\n"),
        Op::Unary(op) => match op {
            Unary::Offset(n) => writeln!(out, " add eax,{n}").unwrap(),
            Unary::Zero(c) => {
                out.push_str(" test eax,eax\n");
                flag(out, condition(c));
            }
            Unary::Negate => out.push_str(" neg eax\n"),
            Unary::Abs => out.push_str(" mov r10d,eax\n neg eax\n cmovs eax,r10d\n"),
            Unary::Double => out.push_str(" shl eax,1\n"),
            Unary::Half => out.push_str(" sar eax,1\n"),
            Unary::Invert => out.push_str(" not eax\n"),
        },
        Op::Binary(op) => match op {
            Binary::Compare(c) => {
                out.push_str(" cmp eax,r10d\n");
                flag(out, condition(c));
            }
            Binary::UnsignedLess => {
                out.push_str(" cmp eax,r10d\n");
                flag(out, "b");
            }
            Binary::UnsignedGreater => {
                out.push_str(" cmp eax,r10d\n");
                flag(out, "a");
            }
            Binary::Subtract => out.push_str(" sub eax,r10d\n"),
            Binary::Min => out.push_str(" cmp eax,r10d\n cmovg eax,r10d\n"),
            Binary::Max => out.push_str(" cmp eax,r10d\n cmovl eax,r10d\n"),
            Binary::And => out.push_str(" and eax,r10d\n"),
            Binary::Or => out.push_str(" or eax,r10d\n"),
            Binary::Xor => out.push_str(" xor eax,r10d\n"),
            Binary::LeftShift | Binary::RightShift => {
                out.push_str(" cmp r10d,31\n jbe 1f\n");
                failure(out, "kf_bad_shift", inst.span.start, word);
                let op = if op == Binary::LeftShift {
                    "shl"
                } else {
                    "shr"
                };
                writeln!(out, " mov ecx,r10d\n {op} eax,cl").unwrap();
            }
        },
        Op::Divide { scaled, result } => {
            out.push_str(" cdqe\n movsxd r10,r10d\n");
            if scaled {
                out.push_str(" imul rax,r10\n movsxd r10,r11d\n");
            }
            if immediate.is_none() {
                out.push_str(" test r10,r10\n jne 1f\n");
                failure(out, "kf_zero_divisor", inst.span.start, word);
            }
            out.push_str(" cqo\n idiv r10\n");
            if result == Division::Both {
                store(out, 2, inst.outputs[0].id);
            }
            if result == Division::Remainder {
                out.push_str(" mov eax,edx\n");
            }
        }
        _ => unreachable!("non-integer operation"),
    }
}
