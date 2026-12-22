//! Lower reachable checked commands and probe dictionaries to native assembly.
#[cfg(all(test, kf_direct_host))]
#[path = "../../../tests/arm64_macos/adapter.rs"]
mod adapter;
mod aggregate;
mod allocation;
mod assembly;
#[cfg(all(test, kf_direct_host))]
#[path = "../../../tests/bench/native_registers.rs"]
mod register_controls;
#[path = "../linux_direct/x86_integer.rs"]
mod x86_integer;
use assembly::Assembly;
pub use assembly::NativeMachine;
mod branches;
mod calls;
#[cfg(all(test, kf_direct_host))]
#[path = "../../../tests/arm64_macos/dictionaries.rs"]
mod dictionaries;
mod frame;
mod integer;
mod loop_homes;
mod parallel;
mod registers;
mod resources;
mod workers;
use super::{CommandSteps, Contracts, TaskChecks};
use crate::checker::{CheckedModule, Op, Word};
use crate::optimizer::{Level, Lowered};
use frame::{Frame, address, constant, load, store};
use resources::Literals;
use std::fmt::Write;

pub fn emit_arm64_macos(
    module: &CheckedModule<'_>,
    contracts: Contracts,
) -> Result<String, String> {
    emit_native(module, contracts, NativeMachine::MacArm64)
}

pub fn emit_native(
    module: &CheckedModule<'_>,
    contracts: Contracts,
    machine: NativeMachine,
) -> Result<String, String> {
    emit_native_with_steps(module, contracts, machine, CommandSteps::Unlimited)
}

pub fn emit_native_with_steps(
    module: &CheckedModule<'_>,
    contracts: Contracts,
    machine: NativeMachine,
    steps: CommandSteps,
) -> Result<String, String> {
    emit_native_optimized(module, contracts, machine, steps, Level::Zero)
}

pub fn emit_native_optimized(
    module: &CheckedModule<'_>,
    contracts: Contracts,
    machine: NativeMachine,
    steps: CommandSteps,
    level: Level,
) -> Result<String, String> {
    let words = contracts.select(module).linked_words();
    let main = words
        .iter()
        .position(|w| w.path.eq_ignore_ascii_case("main"))
        .ok_or_else(|| format!("{} requires a private main ( -- i32 )", machine.name()))?;
    let mut assembly = Assembly::new(machine);
    assembly.global("kf_entry_v1");
    emit_level(
        level,
        &mut assembly,
        words,
        vec![main],
        None,
        TaskChecks::for_program(
            command_meter(words) || steps.limit().is_some(),
            steps.limit().is_some(),
        ),
    )?;
    assembly.data(false);
    assembly.push_str(".p2align 3\n");
    assembly.global("kf_command_policy_v2");
    writeln!(
        assembly,
        " .quad {}\n .byte {}, {}",
        steps.limit().unwrap_or(0),
        u8::from(steps.limit().is_some()),
        u8::from(command_meter(words))
    )
    .unwrap();
    Ok(assembly.finish())
}

fn command_meter(words: &[Word<'_>]) -> bool {
    super::uses_tasks(words)
        || super::has_contracts(words)
        || words.iter().any(super::component::owned)
}

pub fn emit_arm64_tests(module: &CheckedModule<'_>) -> Result<String, String> {
    emit_native_tests(module, NativeMachine::MacArm64)
}

pub fn emit_native_tests(
    module: &CheckedModule<'_>,
    machine: NativeMachine,
) -> Result<String, String> {
    emit_native_tests_optimized(module, machine, Level::Zero)
}
pub fn emit_native_tests_optimized(
    module: &CheckedModule<'_>,
    machine: NativeMachine,
    level: Level,
) -> Result<String, String> {
    let harness = super::harness::Harness::new(module)?;
    let probes = harness.first..harness.words.len();
    let mut assembly = Assembly::new(machine);
    emit_level(
        level,
        &mut assembly,
        &harness.words,
        probes.clone().collect(),
        Some(&harness),
        TaskChecks::Counted,
    )?;
    assembly.data(false);
    assembly.push_str(".p2align 3\n");
    assembly.global("kf_probe_count");
    writeln!(assembly, " .quad {}", probes.len()).unwrap();
    assembly.data(true);
    assembly.push_str(".p2align 3\n");
    assembly.global("kf_probes");
    for id in probes {
        writeln!(
            assembly,
            " .quad Lword{id}, {}, {}",
            harness.words[id].inputs.len(),
            harness.results(id).unwrap().len()
        )
        .unwrap();
    }
    Ok(assembly.finish())
}

#[cfg(all(test, kf_direct_host))]
fn emit_reachable<'a>(
    assembly: &mut Assembly,
    words: &[Word<'a>],
    pending: Vec<usize>,
    harness: Option<&super::harness::Harness<'a>>,
    checks: TaskChecks,
) -> Result<(), String> {
    let level = match std::env::var("KF_TEST_OPT").as_deref() {
        Ok("1") => Level::One,
        Ok("0") | Err(_) => Level::Zero,
        _ => return Err("invalid KF_TEST_OPT".into()),
    };
    emit_level(level, assembly, words, pending, harness, checks)
}

fn emit_level<'a>(
    level: Level,
    assembly: &mut Assembly,
    words: &[Word<'a>],
    mut pending: Vec<usize>,
    harness: Option<&super::harness::Harness<'a>>,
    checks: TaskChecks,
) -> Result<(), String> {
    let mut growth = crate::optimizer::MODULE_GROWTH;
    let mut literals = Literals::default();
    let mut scalar_targets = vec![false; words.len()];
    if level == Level::One && assembly.scalar_calls {
        for i in words.iter().flat_map(|w| &w.instructions) {
            if let Op::Call(target) = i.op
                && calls::eligible(&words[target])
                && harness.is_none_or(|h| target < h.first)
            {
                scalar_targets[target] = true;
            }
        }
    }
    let mut emitted = vec![false; words.len()];
    while let Some(id) = pending.pop() {
        if std::mem::replace(&mut emitted[id], true) {
            continue;
        }
        let word = &words[id];
        let results = harness
            .and_then(|h| h.results(id))
            .unwrap_or(word.output.as_slice());
        let plan = Lowered::new(words, id, level, results, &mut growth)?;
        assembly.allocation = if level == Level::One {
            allocation::Allocation::new(&plan.word, results, assembly.machine)
        } else {
            Default::default()
        };
        emit_word(
            assembly,
            id,
            &plan,
            &mut literals,
            results,
            checks,
            &scalar_targets,
        )?;
        pending.extend(word.instructions.iter().filter_map(|i| match i.op {
            Op::Call(target) | Op::Quote(target) => Some(target),
            _ => None,
        }));
    }
    assembly.data(false);
    assembly.global("kf_command_meter");
    writeln!(assembly, " .byte {}", u8::from(checks != TaskChecks::None)).unwrap();
    literals.descriptors(assembly, words);
    Ok(())
}
fn emit_word<'a>(
    out: &mut Assembly,
    id: usize,
    plan: &Lowered<'a>,
    literals: &mut Literals<'a>,
    results: &[crate::checker::Value],
    checks: TaskChecks,
    scalar_targets: &[bool],
) -> Result<(), String> {
    let word = &plan.word;
    writeln!(out, "Lword{id}:").unwrap();
    let frame = Frame::new(word, out.allocation.used);
    let fast = scalar_targets[id];
    if fast {
        calls::adapter(out, id, word.inputs.len());
    }
    frame.enter(out, &word.inputs, fast);
    let fused = if out.fuse_branches && out.allocation.used != 0 {
        branches::candidates(word, results)
    } else {
        vec![false; word.instructions.len()]
    };

    for (pc, inst) in word.instructions.iter().enumerate() {
        writeln!(out, "L{id}_{pc}:").unwrap();
        #[cfg(test)]
        if let Some((origin, index)) = plan.sites[pc].source {
            writeln!(out, "/* checked {origin} {index} */").unwrap();
        }
        if checks == TaskChecks::Counted && plan.sites[pc].weight != 1 {
            let width = plan.sites[pc].weight as usize;
            if width > 1 {
                constant(out, 0, plan.sites[pc].weight);
                out.call("kf_try_steps_v2");
                out.isa(" cbnz w0, 2f\n", " test eax,eax\n jnz 2f\n");
                for site in &word.instructions[pc..pc + width] {
                    resources::helper(out, "tick", site.span.start, id);
                }
                out.push_str("2:\n");
            }
        } else if let Some(helper) = plan.sites[pc].original.and_then(|op| checks.helper(op)) {
            resources::helper(out, helper, inst.span.start, id);
        }
        if fused[pc] {
            continue;
        }
        let delayed = pc
            .checked_sub(1)
            .filter(|&p| fused[p])
            .map(|p| &word.instructions[p]);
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
                out.isa(" cbnz w9, 1f\n", " test eax,eax\n jnz 1f\n");
                out.context();
                constant(out, 1, inst.span.start as u32);
                constant(out, 2, post as u32);
                out.call("kf_contract_failed");
                out.jump(&format!("Lreturn{id}"));
                out.push_str("1:\n");
                continue;
            }
            Op::Quote(target) => constant(out, 9, target as u32),
            Op::Borrow | Op::BorrowMut | Op::ReadSlot { borrow: true, .. } => {
                load(out, 9, inputs[0].id)
            }
            Op::ReadSlot { borrow: false, .. } | Op::Dup | Op::PeekReturn => {
                if inputs[0].ty == crate::syntax::Type::I32 && out.allocation.used != 0 {
                    registers::copy(out, inputs[0].id, outputs.last().unwrap().id);
                    continue;
                }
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
                out.isa(
                    " ldur w10, [x29, #-20]\n add w9, w9, w10\n",
                    " add eax,[rbp-20]\n",
                );
            }
            Op::Call(_) | Op::Execute => {
                calls::emit(out, word, id, inst, &frame, scalar_targets);
                continue;
            }
            Op::If { otherwise } => {
                if let Some(cmp) = delayed {
                    branches::jump(out, cmp, true, "1f");
                } else {
                    load(out, 9, inputs[0].id);
                    out.isa(" cbnz w9, 1f\n", " test eax,eax\n jnz 1f\n");
                }
                out.jump(&format!("L{id}_{otherwise}"));
                out.push_str("1:\n");
                continue;
            }
            Op::Else { after } | Op::Repeat { start: after, .. } => {
                frame.parallel_copy(out, inputs, outputs);
                out.jump(&format!("L{id}_{after}"));
                continue;
            }
            Op::Then => {
                frame.parallel_copy(out, inputs, outputs);
                continue;
            }
            Op::LoopTest { until, after } => {
                if let Some(cmp) = delayed {
                    branches::jump(out, cmp, until, "1f");
                } else {
                    load(out, 9, inputs[0].id);
                    if until {
                        out.isa(" cbnz w9, 1f\n", " test eax,eax\n jnz 1f\n");
                    } else {
                        out.isa(" cbz w9, 1f\n", " test eax,eax\n jz 1f\n");
                    }
                }
                out.jump(&format!("L{id}_{}", pc + 1));
                out.push_str("1:\n");
                frame.parallel_copy(out, &inputs[1..], outputs);
                out.jump(&format!("L{id}_{after}"));
                continue;
            }
            Op::Emit | Op::Print | Op::Cr => {
                let helper = if inst.op == Op::Print {
                    "number"
                } else {
                    "emit"
                };
                out.context();
                if inst.op == Op::Cr {
                    constant(out, 1, 10);
                } else {
                    load(out, 1, inputs[0].id);
                }
                constant(out, 2, inst.span.start as u32);
                out.call(&format!("kf_{helper}"));
                out.isa(" cbz w0, 1f\n", " test eax,eax\n jz 1f\n");
                out.jump(&format!("Lreturn{id}"));
                out.push_str("1:\n");
                continue;
            }
            Op::Add
            | Op::Multiply
            | Op::Binary(_)
            | Op::Unary(_)
            | Op::Within
            | Op::Divide { .. } => {
                if registers::arithmetic(out, inst, plan.sites[pc].immediate) {
                    continue;
                }
                if out.x86() {
                    x86_integer::lower(out, inst, id, plan.sites[pc].immediate);
                } else {
                    integer::lower(out, inst, id, plan.sites[pc].immediate);
                }
            }
            _ if workers::lower(out, inst, word, id) => {}
            _ if aggregate::lower(out, inst, &frame, id) => continue,
            _ if resources::lower(out, inst, id) => {}
            Op::Ui(_) => {
                return Err(format!(
                    "{}: {} at bytes {}..{}: UI words require an interactive browser session",
                    out.machine.name(),
                    word.path,
                    inst.span.start,
                    inst.span.end
                ));
            }
            op => {
                return Err(format!(
                    "{}: {} at bytes {}..{}: unsupported {op:?}",
                    out.machine.name(),
                    word.path,
                    inst.span.start,
                    inst.span.end
                ));
            }
        }
        if let Some(value) = outputs.last() {
            store(out, 9, value.id);
        }
    }
    writeln!(out, "L{id}_{}:", word.instructions.len()).unwrap();
    if fast {
        load(out, if out.x86() { 2 } else { 1 }, results[0].id);
    } else if !results.is_empty() {
        out.isa(" ldur x2, [x29, #-8]\n", " mov rdx,[rbp-8]\n");
        for (index, value) in results.iter().enumerate() {
            load(out, 9, value.id);
            frame::access(out, "str", 9, "x2", index);
        }
    }
    out.isa(" mov w0, #0\n", " xor eax,eax\n");
    writeln!(out, "Lreturn{id}:").unwrap();
    frame.preserved(out, true);
    out.isa(
        " mov sp, x29\n ldp x29, x30, [sp], #16\n ret\n",
        " leave\n ret\n",
    );
    Ok(())
}

// Only quotations with this checked effect may enter the call ABI.
fn select_target(out: &mut Assembly, word: &Word<'_>, token: crate::checker::Value) {
    load(out, 10, token.id);
    for target in super::quoted_targets(word, token.ty) {
        constant(out, 11, target as u32);
        out.isa(" cmp w10, w11\n b.ne 1f\n", " cmp r10d,r11d\n jne 1f\n");
        out.label_address(12, "r8", &format!("Lword{target}"));
        out.jump("2f");
        out.push_str("1:\n");
    }
    out.isa(" brk #0\n2:\n", " ud2\n2:\n");
}
