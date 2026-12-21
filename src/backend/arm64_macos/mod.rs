//! Lower the reachable, checked command and probe dictionaries to Darwin AArch64 assembly.
#[cfg(all(test, target_os = "macos", target_arch = "aarch64"))]
#[path = "../../../tests/arm64_macos/adapter.rs"]
mod adapter;
mod aggregate;
#[cfg(all(test, target_os = "macos", target_arch = "aarch64"))]
#[path = "../../../tests/arm64_macos/dictionaries.rs"]
mod dictionaries;
mod frame;
mod integer;
mod resources;
mod workers;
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
    emit_reachable(&mut assembly, words, vec![main], None, command_meter(words))?;
    Ok(assembly)
}

fn command_meter(words: &[Word<'_>]) -> bool {
    super::uses_tasks(words)
        || super::has_contracts(words)
        || words.iter().any(super::component::owned)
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
            Op::Call(target) | Op::Quote(target) => Some(target),
            _ => None,
        }));
    }
    writeln!(
        assembly,
        ".section __TEXT,__const\n.globl _kf_command_meter\n_kf_command_meter: .byte {}",
        u8::from(metered)
    )
    .unwrap();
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
            Op::ContractStart => continue,
            Op::ContractCheck { post } => {
                load(out, 9, inputs[0].id);
                out.push_str(" cbnz w9, 1f\n ldur x0, [x29, #-16]\n");
                constant(out, 1, inst.span.start as u32);
                constant(out, 2, post as u32);
                writeln!(out, " bl _kf_contract_failed\n b Lreturn{id}\n1:").unwrap();
                continue;
            }
            Op::Quote(target) => constant(out, 9, target as u32),
            Op::Borrow | Op::BorrowMut | Op::ReadSlot { borrow: true, .. } => {
                load(out, 9, inputs[0].id)
            }
            Op::ReadSlot { borrow: false, .. } | Op::Dup | Op::PeekReturn => {
                aggregate::copy(out, inputs[0], inst.span.start, id);
            }
            Op::Stack(rule) => {
                for &i in rule.discard {
                    resources::release(out, inputs[i], inst.span.start, id);
                }
                for (&source, dest) in rule.copy.iter().zip(&outputs[rule.keep.len()..]) {
                    aggregate::copy(out, inputs[source], inst.span.start, id);
                    store(out, 9, dest.id);
                }
                continue;
            }
            Op::Depth => {
                constant(out, 9, inst.prefix_len as u32);
                out.push_str(" ldur w10, [x29, #-20]\n add w9, w9, w10\n");
            }
            Op::Call(_) | Op::Execute => {
                let args = if inst.op == Op::Execute {
                    let (token, args) = inputs.split_last().unwrap();
                    select_target(out, word, *token);
                    args
                } else {
                    inputs
                };
                for (index, input) in args.iter().enumerate() {
                    load(out, 9, input.id);
                    store(out, 9, frame.scratch + index);
                }
                out.push_str(" ldur x0, [x29, #-16]\n");
                address(out, 1, frame.scratch);
                address(out, 2, outputs.first().map_or(frame.scratch, |v| v.id));
                constant(out, 3, inst.prefix_len as u32);
                out.push_str(" ldur w9, [x29, #-20]\n add w3, w3, w9\n");
                if let Op::Call(target) = inst.op {
                    writeln!(out, " bl Lword{target}").unwrap();
                } else {
                    out.push_str(" blr x12\n");
                }
                out.push_str(" cbz w0, 1f\n ldur x0, [x29, #-16]\n");
                constant(out, 1, inst.span.start as u32);
                writeln!(out, " bl _kf_record_call\n b Lreturn{id}\n1:").unwrap();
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
            _ if workers::lower(out, inst, word, id) => {}
            _ if aggregate::lower(out, inst, &frame, id) => continue,
            _ if resources::lower(out, inst, id) => {}
            Op::Ui(_) => {
                return Err(format!(
                    "arm64-macos-direct: {} at bytes {}..{}: UI words require an interactive browser session",
                    word.path, inst.span.start, inst.span.end
                ));
            }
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

// Only quotations with this checked effect may enter the call ABI.
fn select_target(out: &mut String, word: &Word<'_>, token: crate::checker::Value) {
    load(out, 10, token.id);
    for target in super::quoted_targets(word, token.ty) {
        constant(out, 11, target as u32);
        writeln!(out," cmp w10, w11\n b.ne 1f\n adrp x12, Lword{target}@PAGE\n add x12, x12, Lword{target}@PAGEOFF\n b 2f\n1:").unwrap();
    }
    out.push_str(" brk #0\n2:\n");
}
