//! Lower the reachable, checked integer dictionary to Darwin AArch64 assembly.
mod frame;
mod integer;
use super::Contracts;
use crate::checker::{CheckedModule, Op, Word};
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
                writeln!(out, " bl Lword{target}\n cbz w0, 1f\n b Lreturn{id}\n1:").unwrap();
                continue;
            }
            Op::If { otherwise } => {
                load(out, 9, inputs[0].id);
                writeln!(out, " cbnz w9, 1f\n b L{id}_{otherwise}\n1:").unwrap();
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
                let exit = if until { "cbnz" } else { "cbz" };
                writeln!(out, " {exit} w9, 1f\n b L{id}_{}\n1:", pc + 1).unwrap();
                frame.parallel_copy(out, &inputs[1..], outputs);
                writeln!(out, " b L{id}_{after}").unwrap();
                continue;
            }
            Op::Emit | Op::Print | Op::Cr => {
                let helper = if inst.op == Op::Print {
                    "number"
                } else {
                    "emit"
                };
                out.push_str(" ldur x0, [x29, #-16]\n");
                if inst.op == Op::Cr {
                    constant(out, 1, 10);
                } else {
                    load(out, 1, inputs[0].id);
                }
                constant(out, 2, inst.span.start as u32);
                writeln!(out, " bl _kf_{helper}\n cbz w0, 1f\n b Lreturn{id}\n1:").unwrap();
                continue;
            }
            Op::Add
            | Op::Multiply
            | Op::Binary(_)
            | Op::Unary(_)
            | Op::Within
            | Op::Divide { .. } => {
                integer::lower(out, inst, id);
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
