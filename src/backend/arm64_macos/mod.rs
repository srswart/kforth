//! Lower the reachable, checked command and probe dictionaries to Darwin AArch64 assembly.
#[cfg(all(test, target_os = "macos", target_arch = "aarch64"))]
#[path = "../../../tests/arm64_macos/adapter.rs"]
mod adapter;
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
    emit_reachable(&mut assembly, words, vec![main], None, false)?;
    Ok(assembly)
}

pub fn emit_arm64_tests(module: &CheckedModule<'_>) -> Result<String, String> {
    let harness = super::harness::Harness::new(module)?;
    let probes = harness.first..harness.words.len();
    let mut assembly = String::from(".text\n.p2align 2\n");
    emit_reachable(
        &mut assembly,
        &harness.words,
        probes.clone().collect(),
        Some(&harness),
        true,
    )?;
    writeln!(
        assembly,
        ".section __TEXT,__const\n.p2align 3\n.globl _kf_probe_count\n_kf_probe_count: .quad {}",
        probes.len()
    )
    .unwrap();
    assembly
        .push_str(".section __DATA_CONST,__const\n.p2align 3\n.globl _kf_probes\n_kf_probes:\n");
    for id in probes {
        writeln!(
            assembly,
            " .quad Lword{id}, {}, {}",
            harness.words[id].inputs.len(),
            harness.results(id).unwrap().len()
        )
        .unwrap();
    }
    Ok(assembly)
}

fn emit_reachable<'a>(
    assembly: &mut String,
    words: &[Word<'a>],
    mut pending: Vec<usize>,
    harness: Option<&super::harness::Harness<'a>>,
    metered: bool,
) -> Result<(), String> {
    let mut literals = Literals::default();
    let mut emitted = vec![false; words.len()];
    while let Some(id) = pending.pop() {
        if std::mem::replace(&mut emitted[id], true) {
            continue;
        }
        let word = &words[id];
        let results = harness
            .and_then(|h| h.results(id))
            .unwrap_or(word.output.as_slice());
        emit_word(assembly, id, word, &mut literals, results, metered)?;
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
    results: &[crate::checker::Value],
    metered: bool,
) -> Result<(), String> {
    writeln!(out, "Lword{id}:").unwrap();
    let frame = Frame::new(word);
    frame.enter(out, &word.inputs);
    for (pc, inst) in word.instructions.iter().enumerate() {
        writeln!(out, "L{id}_{pc}:").unwrap();
        if metered {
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
    if !results.is_empty() {
        out.push_str(" ldur x2, [x29, #-8]\n");
        for (index, value) in results.iter().enumerate() {
            load(out, 9, value.id);
            frame::access(out, "str", 9, "x2", index);
        }
    }
    writeln!(
        out,
        " mov w0, #0\nLreturn{id}:\n mov sp, x29\n ldp x29, x30, [sp], #16\n ret"
    )
    .unwrap();
    Ok(())
}
