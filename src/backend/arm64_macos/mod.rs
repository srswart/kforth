//! Lower the reachable, checked integer dictionary to Darwin AArch64 assembly.
mod frame;
use super::Contracts;
use crate::checker::{Binary, CheckedModule, Comparison, Op, Unary, Word};
use frame::{Frame, address, constant, load, store};
use std::fmt::Write;

pub fn emit_arm64_macos(
    module: &CheckedModule<'_>,
    contracts: Contracts,
) -> Result<String, String> {
    let words = contracts.select(module).linked_words();
    let main = words
        .iter()
        .position(|w| w.path.eq_ignore_ascii_case("main"))
        .ok_or("arm64-macos-direct requires a private main ( -- i32 )")?;
    let mut assembly = String::from(".text\n.p2align 2\n.globl _kf_entry_v1\n");
    let mut pending = vec![main];
    let mut emitted = vec![false; words.len()];
    while let Some(id) = pending.pop() {
        if std::mem::replace(&mut emitted[id], true) {
            continue;
        }
        if id == main {
            assembly.push_str("_kf_entry_v1:\n");
        }
        let word = &words[id];
        emit_word(&mut assembly, id, word)?;
        pending.extend(word.instructions.iter().filter_map(|i| match i.op {
            Op::Call(target) => Some(target),
            _ => None,
        }));
    }
    Ok(assembly)
}

fn emit_word(out: &mut String, id: usize, word: &Word<'_>) -> Result<(), String> {
    writeln!(out, "Lword{id}:").unwrap();
    let frame = Frame::new(word);
    frame.enter(out, &word.inputs);
    for (pc, inst) in word.instructions.iter().enumerate() {
        writeln!(out, "L{id}_{pc}:").unwrap();
        let inputs = &inst.inputs;
        let outputs = &inst.outputs;
        match inst.op {
            Op::Integer(n) => constant(out, 9, n as u32),
            Op::Swap | Op::ToReturn | Op::FromReturn | Op::Drop | Op::Begin { .. } => continue,
            Op::Dup | Op::PeekReturn => load(out, 9, inputs[0].id),
            Op::Stack(rule) => {
                for (&source, dest) in rule.copy.iter().zip(&outputs[rule.keep.len()..]) {
                    load(out, 9, inputs[source].id);
                    store(out, 9, dest.id);
                }
                continue;
            }
            Op::Depth => {
                constant(out, 9, inst.prefix_len as u32);
                out.push_str(" ldur w10, [x29, #-20]\n add w9, w9, w10\n");
            }
            Op::Call(target) => {
                for (index, input) in inputs.iter().enumerate() {
                    load(out, 9, input.id);
                    store(out, 9, frame.scratch + index);
                }
                out.push_str(" ldur x0, [x29, #-16]\n");
                address(out, 1, frame.scratch);
                address(out, 2, outputs.first().map_or(frame.scratch, |v| v.id));
                constant(out, 3, inst.prefix_len as u32);
                out.push_str(" ldur w9, [x29, #-20]\n add w3, w3, w9\n");
                writeln!(out, " bl Lword{target}\n cbnz w0, Lreturn{id}").unwrap();
                continue;
            }
            Op::If { otherwise } => {
                load(out, 9, inputs[0].id);
                writeln!(out, " cbz w9, L{id}_{otherwise}").unwrap();
                continue;
            }
            Op::Else { after } | Op::Repeat { start: after, .. } => {
                frame.parallel_copy(out, inputs, outputs);
                writeln!(out, " b L{id}_{after}").unwrap();
                continue;
            }
            Op::Then => {
                frame.parallel_copy(out, inputs, outputs);
                continue;
            }
            Op::LoopTest { until, after } => {
                load(out, 9, inputs[0].id);
                let branch = if until { "cbz" } else { "cbnz" };
                writeln!(out, " {branch} w9, L{id}_{}", pc + 1).unwrap();
                frame.parallel_copy(out, &inputs[1..], outputs);
                writeln!(out, " b L{id}_{after}").unwrap();
                continue;
            }
            Op::Add | Op::Multiply | Op::Binary(Binary::Subtract | Binary::Max) => {
                load(out, 9, inputs[0].id);
                load(out, 10, inputs[1].id);
                out.push_str(match inst.op {
                    Op::Add => " add w9, w9, w10\n",
                    Op::Multiply => " mul w9, w9, w10\n",
                    Op::Binary(Binary::Max) => " cmp w9, w10\n csel w9, w9, w10, gt\n",
                    _ => " sub w9, w9, w10\n",
                });
            }
            Op::Unary(op) => {
                load(out, 9, inputs[0].id);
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
            op => {
                return Err(format!(
                    "arm64-macos-direct: {} at bytes {}..{}: unsupported {op:?}",
                    word.path, inst.span.start, inst.span.end
                ));
            }
        }
        store(out, 9, outputs.last().expect("checked result").id);
    }
    writeln!(out, "L{id}_{}:", word.instructions.len()).unwrap();
    if let Some(result) = word.output {
        load(out, 9, result.id);
        out.push_str(" ldur x2, [x29, #-8]\n str w9, [x2]\n");
    }
    writeln!(
        out,
        " mov w0, #0\nLreturn{id}:\n mov sp, x29\n ldp x29, x30, [sp], #16\n ret"
    )
    .unwrap();
    Ok(())
}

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
