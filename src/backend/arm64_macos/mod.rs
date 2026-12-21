//! Lower the reachable, checked integer dictionary to Darwin AArch64 assembly.
mod frame;
mod integer;
mod resources;
use super::Contracts;
use crate::checker::{CheckedModule, Op, Word};
use frame::{Frame, address, constant, load, store};
use resources::Literals;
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
    let mut assembly = String::from(".text\n.p2align 2\n.globl _kf_entry_v1\n_kf_entry_v1:\n");
    emit_reachable(&mut assembly, words, vec![main], None)?;
    Ok(assembly)
}

fn emit_reachable<'a>(
    assembly: &mut String,
    words: &[Word<'a>],
    mut pending: Vec<usize>,
    harness: Option<&super::harness::Harness<'a>>,
) -> Result<(), String> {
    let mut literals = Literals::default();
    let mut emitted = vec![false; words.len()];
    while let Some(id) = pending.pop() {
        if std::mem::replace(&mut emitted[id], true) {
            continue;
        }
        let word = &words[id];
        emit_word(assembly, id, word, &mut literals, harness)?;
        pending.extend(word.instructions.iter().filter_map(|i| match i.op {
            Op::Call(target) => Some(target),
            _ => None,
        }));
    }
    literals.descriptors(assembly, words);
    Ok(())
}
fn emit_word<'a>(
    out: &mut String,
    id: usize,
    word: &Word<'a>,
    literals: &mut Literals<'a>,
    harness: Option<&super::harness::Harness<'a>>,
) -> Result<(), String> {
    writeln!(out, "Lword{id}:").unwrap();
    let frame = Frame::new(word);
    frame.enter(out, &word.inputs);
    for (pc, inst) in word.instructions.iter().enumerate() {
        writeln!(out, "L{id}_{pc}:").unwrap();
        if harness.is_some() {
            resources::helper(out, "tick", inst.span.start, id);
        }
        let inputs = &inst.inputs;
        let outputs = &inst.outputs;
        match inst.op {
            Op::Integer(n) => constant(out, 9, n as u32),
            Op::Swap | Op::ToReturn | Op::FromReturn | Op::Begin { .. } => continue,
            Op::Drop => {
                resources::release(out, inputs[0], inst.span.start, id);
                continue;
            }
            Op::Cell(slot) | Op::BufferCell(slot) => constant(out, 9, slot as u32),
            Op::Text(text) => {
                constant(out, 1, literals.intern(text) as u32);
                resources::helper(out, "literal", inst.span.start, id);
            }
            Op::Borrow
            | Op::BorrowMut
            | Op::ReadSlot {
                borrow: false,
                snapshot: false,
            }
            | Op::Dup
            | Op::PeekReturn => load(out, 9, inputs[0].id),
            Op::Stack(rule) => {
                for &i in rule.discard {
                    resources::release(out, inputs[i], inst.span.start, id);
                }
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
            _ if resources::lower(out, inst, id) => {}
            op => {
                return Err(format!(
                    "arm64-macos-direct: {} at bytes {}..{}: unsupported {op:?}",
                    word.path, inst.span.start, inst.span.end
                ));
            }
        }
        if let Some(value) = outputs.last() {
            store(out, 9, value.id);
        }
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
