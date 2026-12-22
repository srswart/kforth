//! Scratch registers w9..w11 hold operands. The final result is in w9.
use super::Assembly;
use super::frame::{constant, load, store};
use crate::checker::{Binary, Comparison, Division, Instruction, Op, Unary};
use std::fmt::Write;

fn condition(cmp: Comparison) -> &'static str {
    match cmp {
        Comparison::Equal => "eq",
        Comparison::NotEqual => "ne",
        Comparison::Less => "lt",
        Comparison::Greater => "gt",
        Comparison::LessEqual => "le",
        Comparison::GreaterEqual => "ge",
    }
}

fn unary(out: &mut Assembly, op: Unary) {
    match op {
        Unary::Offset(n) => {
            constant(out, 10, n as u32);
            out.push_str(" add w9, w9, w10\n");
        }
        Unary::Zero(cmp) => {
            writeln!(out, " cmp w9, #0\n csetm w9, {}", condition(cmp)).unwrap();
        }
        Unary::Negate => out.push_str(" neg w9, w9\n"),
        Unary::Abs => out.push_str(" cmp w9, #0\n cneg w9, w9, lt\n"),
        Unary::Double => out.push_str(" lsl w9, w9, #1\n"),
        Unary::Half => out.push_str(" asr w9, w9, #1\n"),
        Unary::Invert => out.push_str(" mvn w9, w9\n"),
    }
}

// The preceding branch skips this failure path, keeping both operands live.
fn failure(out: &mut Assembly, helper: &str, byte: usize, word: usize) {
    out.push_str(" ldur x0, [x29, #-16]\n");
    constant(out, 1, byte as u32);
    out.call(&format!("kf_{helper}"));
    writeln!(out, " b Lreturn{word}\n1:").unwrap();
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
            "lsl"
        } else {
            "lsr"
        };
        writeln!(out, " {mnemonic} w9, w9, #{count}").unwrap();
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
        Op::Unary(op) => unary(out, op),
        Op::Add => out.push_str(" add w9, w9, w10\n"),
        Op::Multiply => out.push_str(" mul w9, w9, w10\n"),
        Op::Within => {
            out.push_str(" sub w9, w9, w10\n sub w11, w11, w10\n cmp w9, w11\n csetm w9, lo\n")
        }
        Op::Binary(op) => match op {
            Binary::Compare(c) => {
                writeln!(out, " cmp w9, w10\n csetm w9, {}", condition(c)).unwrap()
            }
            Binary::UnsignedLess => out.push_str(" cmp w9, w10\n csetm w9, lo\n"),
            Binary::UnsignedGreater => out.push_str(" cmp w9, w10\n csetm w9, hi\n"),
            Binary::Subtract => out.push_str(" sub w9, w9, w10\n"),
            Binary::Min => out.push_str(" cmp w9, w10\n csel w9, w9, w10, lt\n"),
            Binary::Max => out.push_str(" cmp w9, w10\n csel w9, w9, w10, gt\n"),
            Binary::And => out.push_str(" and w9, w9, w10\n"),
            Binary::Or => out.push_str(" orr w9, w9, w10\n"),
            Binary::Xor => out.push_str(" eor w9, w9, w10\n"),
            Binary::LeftShift | Binary::RightShift => {
                out.push_str(" cmp w10, #31\n b.ls 1f\n");
                failure(out, "bad_shift", inst.span.start, word);
                let op = if op == Binary::LeftShift {
                    "lsl"
                } else {
                    "lsr"
                };
                writeln!(out, " {op} w9, w9, w10").unwrap();
            }
        },
        Op::Divide { scaled, result } => {
            if scaled {
                out.push_str(" smull x9, w9, w10\n sxtw x10, w11\n");
            } else {
                out.push_str(" sxtw x9, w9\n sxtw x10, w10\n");
            }
            if immediate.is_none() {
                out.push_str(" cbnz x10, 1f\n");
                failure(out, "zero_divisor", inst.span.start, word);
            }
            out.push_str(" sdiv x11, x9, x10\n");
            if result != Division::Quotient {
                out.push_str(" msub x9, x11, x10, x9\n");
                if result == Division::Both {
                    store(out, 9, inst.outputs[0].id);
                }
            }
            if result != Division::Remainder {
                out.push_str(" mov w9, w11\n");
            }
        }
        _ => unreachable!("integer instruction"),
    }
}
