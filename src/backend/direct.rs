//! Direct Wasm MVP emission. Link checked word IDs to private function indices.
mod bindings;
mod channels;
mod exchange;
mod output;
mod records;
mod sequences;
mod storage;
mod strings;
mod tasks;

use super::{
    Binary, CheckedModule, Comparison, Division, Op, Type, Unary, Value, Word, check_export_name,
    quoted_targets, uses_output,
};
use crate::{
    optimizer::{Level, Lowered},
    syntax::Resource,
};
use wasm_encoder::{
    BlockType, CodeSection, ConstExpr, DataSection, ExportKind, ExportSection, Function,
    FunctionSection, GlobalSection, GlobalType, InstructionSink, MemorySection, MemoryType, Module,
    TypeSection, ValType,
};
use wasmparser::{Validator, WasmFeatures};

#[derive(Clone, Copy)]
struct Callee {
    function: u32,
    needs_depth: bool,
}

/// Compile a checked program in the direct subset without invoking Cargo or emitting Rust.
pub fn emit_wasm(module: &CheckedModule<'_>) -> Result<Vec<u8>, String> {
    emit_wasm_checked(module, super::Contracts::Off)
}

pub fn emit_wasm_checked(
    module: &CheckedModule<'_>,
    contracts: super::Contracts,
) -> Result<Vec<u8>, String> {
    emit_wasm_optimized(module, contracts, Level::Zero)
}
pub fn emit_wasm_optimized(
    module: &CheckedModule<'_>,
    contracts: super::Contracts,
    level: Level,
) -> Result<Vec<u8>, String> {
    emit_module(contracts.select(module).compiled_words(), None, level)
}

/// Emit a single harness. Each probe runs in a fresh instance and publishes
/// its ordered integers through bounded globals only after successful execution.
pub fn emit_wasm_tests(module: &CheckedModule<'_>) -> Result<Vec<u8>, String> {
    emit_wasm_tests_optimized(module, Level::Zero)
}
pub fn emit_wasm_tests_optimized(
    module: &CheckedModule<'_>,
    level: Level,
) -> Result<Vec<u8>, String> {
    let tests = super::harness::Harness::new(module)?;
    emit_module(&tests.words, Some(&tests), level)
}

fn emit_module(
    words: &[Word<'_>],
    tests: Option<&super::harness::Harness<'_>>,
    level: Level,
) -> Result<Vec<u8>, String> {
    if let Some(word) = words.iter().find(|w| {
        matches!(w.origin, crate::checker::Origin::Enum(_)) && !w.output.unwrap().ty.is_copy()
    }) {
        return Err(format!(
            "wasm-direct: owned enum payloads are not supported in {}",
            word.path
        ));
    }
    let owned = tests.is_none() && words.iter().any(super::component::owned);
    if owned {
        super::component::validate_exports(words)?;
    }
    let mut types = TypeSection::new();
    let mut funcs = FunctionSection::new();
    let mut public = Vec::new();
    let writers = persistent_writers(words);
    let mut code = CodeSection::new();
    let mut exports = ExportSection::new();
    let mut globals = GlobalSection::new();

    let mut data = DataSection::new();
    let output = uses_output(words).then(|| {
        exports.export("memory", ExportKind::Memory, 0);
        output::globals(&mut globals);
        output::helpers(&mut types, &mut funcs, &mut code, &mut exports)
    });

    let records = records::Records::new(words);
    let store = storage::Storage::build(
        words,
        &records,
        &mut types,
        &mut funcs,
        &mut code,
        &mut globals,
        &mut data,
    )?;
    if store.is_some() && output.is_none() {
        exports.export("memory", ExportKind::Memory, 0);
    }

    let exchange = owned.then(|| {
        exchange::Exchange::build(
            store.as_ref().expect("owned storage"),
            &mut types,
            &mut funcs,
            &mut code,
            &mut globals,
            &mut exports,
        )
    });
    let sites =
        super::has_contracts(words).then(|| (global(&mut globals, 0), global(&mut globals, 0)));
    let scheduler =
        (owned || tests.is_some() || sites.is_some() || super::uses_tasks(words)).then(|| {
            tasks::Scheduler::build(
                store.as_ref().is_some_and(|s| s.strings.is_some()),
                &mut types,
                &mut funcs,
                &mut code,
                &mut globals,
            )
        });

    // Templates, compiler words and generic definitions have no runtime body.
    // Declare all bodies first: a call can reference a later private instance.
    let mut callees = vec![None; words.len()];
    for (index, word) in words.iter().enumerate() {
        if word.emitted() {
            let arity = word.inputs.len() + usize::from(word.needs_depth);
            callees[index] = Some(Callee {
                function: declare(&mut types, &mut funcs, arity, word.output.is_some()),
                needs_depth: word.needs_depth,
            });
        }
    }

    let results = globals.len();
    if let Some(h) = tests {
        let width = (h.first..words.len())
            .map(|id| h.results(id).unwrap().len())
            .max()
            .unwrap_or(0);
        for _ in 0..width {
            global(&mut globals, 0);
        }
    }
    let scratch = globals.len();
    let mut growth = crate::optimizer::MODULE_GROWTH;
    for (index, (word, callee)) in words.iter().zip(&callees).enumerate() {
        let Some(callee) = callee else { continue };
        let error = |reason: &str| format!("wasm-direct: unsupported {reason} in `{}`", word.path);
        if let Some(value) = values(word).find(|v| {
            !matches!(
                v.ty,
                Type::I32
                    | Type::Xt(_)
                    | Type::Cell
                    | Type::BufferCell
                    | Type::Buffer
                    | Type::Str
                    | Type::String
                    | Type::Task(_)
                    | Type::Sender(_)
                    | Type::Receiver(_)
                    | Type::Sending(_)
                    | Type::Image
                    | Type::Sequence(_)
                    | Type::Optional(_)
                    | Type::Record(_)
                    | Type::Shared(
                        Resource::Buffer
                            | Resource::String
                            | Resource::Image
                            | Resource::Optional(_)
                            | Resource::Record(_)
                            | Resource::Sequence(_)
                    )
                    | Type::Exclusive(
                        Resource::Buffer
                            | Resource::String
                            | Resource::Image
                            | Resource::Sequence(_)
                    )
            )
        }) {
            return Err(error(&format!("type {}", value.ty)));
        }
        if word.exported {
            if tests.is_none() {
                check_export_name(word.name)?;
            }
            public.push((callee.function, word, writers[index]));
        }
        let roots = tests
            .and_then(|h| h.results(index))
            .unwrap_or(word.output.as_slice());
        let plan = Lowered::new(words, index, level, roots, &mut growth)?;
        let word = &plan.word;
        let frame = records.frame(word, &mut globals, scratch);
        let temps = store
            .as_ref()
            .and_then(|s| s.sequences.as_ref())
            .map_or(0, sequences::Pool::temps);
        let locals = frame.end - word.inputs.len() as u32 + temps;
        let mut body = Function::new([(locals + u32::from(sites.is_some()), ValType::I32)]);
        let instrumentation = Instrumentation {
            scheduler: scheduler.as_ref(),
            sites,
            caller: frame.end + temps + u32::from(word.needs_depth),
        };
        lower(
            &plan,
            &callees,
            output,
            store.as_ref(),
            instrumentation,
            &frame,
            &mut body.instructions(),
        )
        .map_err(|op| error(&op))?;
        if let Some(values) = tests.and_then(|h| h.results(index)) {
            for (slot, value) in values.iter().enumerate() {
                body.instructions()
                    .local_get(value.id as u32)
                    .global_set(results + slot as u32);
            }
        }
        body.instructions().end();
        code.function(&body);
    }
    // Append wrappers after all checked bodies so internal calls keep their
    // linked indices. A host call starts with no data below its arguments.
    if public.is_empty() {
        return Err("wasm-direct requires at least one exported word".into());
    }
    let managed = output.is_some() || store.is_some() || scheduler.is_some();
    for (index, word, writes) in public {
        let target = if word.needs_depth || managed {
            let boundary = exchange.as_ref().filter(|_| super::component::owned(word));
            let arity = if boundary.is_some() {
                super::component::flat_arity(word)
            } else {
                word.inputs.len()
            };
            let wrapper = declare(&mut types, &mut funcs, arity, word.output.is_some());
            let owned_result = boundary.zip(
                word.output
                    .map(|v| v.ty)
                    .filter(|ty| matches!(ty, Type::Buffer | Type::String)),
            );
            let result_local = arity as u32;
            let mut body = Function::new(owned_result.map(|_| (1, ValType::I32)));
            let mut out = body.instructions();
            if let Some(abi) = &exchange {
                abi.ready(&mut out);
            }
            if let Some((site, call)) = sites {
                out.i32_const(0)
                    .global_set(site)
                    .i32_const(0)
                    .global_set(call);
            }
            if output.is_some() {
                output::start(&mut out);
            }
            if let Some(store) = &store {
                store.start(&mut out, writes);
                if let Some(abi) = &exchange {
                    abi.begin(&mut out, store, word);
                }
            }
            if let Some(tasks) = &scheduler {
                tasks.start(&mut out);
            }
            if let Some(abi) = boundary {
                abi.inputs(&mut out, store.as_ref().unwrap(), word);
            } else {
                for input in &word.inputs {
                    out.local_get(input.id as u32);
                }
            }
            if word.needs_depth {
                out.i32_const(0);
            }
            out.call(index);
            if let Some((abi, ty)) = owned_result {
                abi.prepare_result(&mut out, store.as_ref().unwrap(), ty, result_local);
            }
            if let Some(store) = &store
                && writes
            {
                store.finish(&mut out);
            }
            if output.is_some() {
                output::finish(&mut out);
            }
            if let Some((abi, _)) = owned_result {
                abi.publish(&mut out, index);
            }
            out.end();
            code.function(&body);
            if let Some((abi, _)) = owned_result {
                abi.post(
                    index,
                    word.name,
                    &mut types,
                    &mut funcs,
                    &mut code,
                    &mut exports,
                );
            }
            wrapper
        } else {
            index
        };
        let name = if tests.is_some() {
            &word.path
        } else {
            word.name
        };
        exports.export(name, ExportKind::Func, target);
    }
    // MVP modules can keep mutable globals private but cannot export them.
    for slot in 0..scratch - results {
        let get = declare(&mut types, &mut funcs, 0, true);
        let mut f = Function::new([]);
        f.instructions().global_get(results + slot).end();
        code.function(&f);
        exports.export(&format!("__kf_slot_{slot}"), ExportKind::Func, get);
    }
    if let Some((site, call)) = sites {
        for (name, id) in [("__kf_contract", site), ("__kf_call", call)] {
            let getter = declare(&mut types, &mut funcs, 0, true);
            let mut f = Function::new([]);
            f.instructions().global_get(id).end();
            code.function(&f);
            exports.export(name, ExportKind::Func, getter);
        }
    }
    let mut wasm = Module::new();
    wasm.section(&types).section(&funcs);
    if output.is_some() || store.is_some() {
        let mut memory = MemorySection::new();
        memory.memory(MemoryType {
            minimum: store.as_ref().map_or(1, storage::Storage::pages),
            maximum: None,
            memory64: false,
            shared: false,
            page_size_log2: None,
        });
        wasm.section(&memory);
    }
    if !globals.is_empty() {
        wasm.section(&globals);
    }
    wasm.section(&exports).section(&code);
    if !data.is_empty() {
        wasm.section(&data);
    }
    let bytes = wasm.finish();
    Validator::new_with_features(WasmFeatures::MVP)
        .validate_all(&bytes)
        .map_err(|e| format!("wasm-direct generated an invalid module: {e}"))?;
    Ok(bytes)
}

// Propagate persistent writes through checked calls, including forward-linked
// generic instances. Indirect dispatch conservatively uses a transaction.
fn persistent_writers(words: &[Word<'_>]) -> Vec<bool> {
    let mut callers = vec![vec![]; words.len()];
    let mut writes = vec![false; words.len()];
    let mut pending = Vec::new();
    for (i, word) in words.iter().enumerate().filter(|(_, w)| w.emitted()) {
        for inst in &word.instructions {
            match inst.op {
                Op::Call(target) => callers[target].push(i),
                Op::Store | Op::PutBuffer | Op::TakeBuffer | Op::Execute | Op::Spawn => {
                    writes[i] = true
                }
                _ => {}
            }
        }
        if writes[i] {
            pending.push(i);
        }
    }
    while let Some(target) = pending.pop() {
        for &caller in &callers[target] {
            if !writes[caller] {
                writes[caller] = true;
                pending.push(caller);
            }
        }
    }
    writes
}

fn global(globals: &mut GlobalSection, initial: i32) -> u32 {
    let index = globals.len();
    let ty = GlobalType {
        val_type: ValType::I32,
        mutable: true,
        shared: false,
    };
    globals.global(ty, &ConstExpr::i32_const(initial));
    index
}

pub(super) fn byte_charge(remaining: u32) -> Function {
    let mut f = Function::new([]);
    let out = &mut f.instructions();
    out.local_get(0).global_get(remaining).i32_gt_u();
    storage::trap_if(out);
    out.global_get(remaining)
        .local_get(0)
        .i32_sub()
        .global_set(remaining)
        .end();
    f
}

// Each body has one type entry in the same order as the function section.
fn declare(
    types: &mut TypeSection,
    funcs: &mut FunctionSection,
    arity: usize,
    returns_value: bool,
) -> u32 {
    let index = funcs.len();
    types.ty().function(
        std::iter::repeat_n(ValType::I32, arity),
        returns_value.then_some(ValType::I32),
    );
    funcs.function(index);
    index
}

fn values<'a>(word: &'a Word<'_>) -> impl Iterator<Item = &'a Value> + Clone {
    word.inputs.iter().chain(&word.output).chain(
        word.instructions
            .iter()
            .flat_map(|i| i.inputs.iter().chain(&i.outputs)),
    )
}

struct Instrumentation<'a> {
    scheduler: Option<&'a tasks::Scheduler>,
    sites: Option<(u32, u32)>,
    caller: u32,
}

fn lower(
    plan: &Lowered<'_>,
    callees: &[Option<Callee>],
    output: Option<output::Helpers>,
    store: Option<&storage::Storage>,
    instrumentation: Instrumentation<'_>,
    frame: &records::Frame<'_>,
    out: &mut InstructionSink<'_>,
) -> Result<(), String> {
    let word = &plan.word;
    let Instrumentation {
        scheduler,
        sites,
        caller,
    } = instrumentation;
    // Keep the incoming site across deeper calls, including typed dispatch.
    if let Some((_, call)) = sites {
        out.global_get(call).local_set(caller);
    }
    let base = frame.end;
    // The trailing private parameter adds one slot. Save it beyond all value
    // IDs before the first temporary reuses its original parameter index.
    let param = word.inputs.len() as u32;
    if word.needs_depth && param != base {
        out.local_get(param).local_set(base);
    }
    // Reserve a temporary after the optional hidden depth parameter.
    let temp = base + u32::from(word.needs_depth);
    let sequences = || {
        store
            .and_then(|s| s.sequences.as_ref())
            .expect("checked sequence")
    };
    frame.receive(out, &word.inputs);
    let strings = || {
        store
            .and_then(|s| s.strings.as_ref())
            .expect("checked string operation")
    };
    for (inst, site) in word.instructions.iter().zip(&plan.sites) {
        let weight = site.weight;
        // Match the generated Rust program, including stack moves and control
        // instructions. BEGIN costs one tick before entering the loop.
        if let Some(tasks) = scheduler
            && weight != 0
        {
            out.i32_const(weight as i32).call(tasks.charge);
        }
        if let Some((_, call)) = sites
            && matches!(inst.op, Op::Call(_) | Op::Execute | Op::Spawn)
        {
            out.i32_const(inst.span.start as i32 + 1).global_set(call);
        }
        let arg = |i: usize| inst.inputs[i].id as u32;
        let release = |out: &mut InstructionSink<'_>, i: usize| {
            if inst.inputs[i].ty == Type::String {
                strings().release(out, arg(i));
            } else if let Type::Sequence(ty) = inst.inputs[i].ty.base_type() {
                let handle = frame.locals(inst.inputs[i]).next_back().unwrap();
                let optional = matches!(inst.inputs[i].ty, Type::Optional(_));
                if optional {
                    out.local_get(handle).if_(wasm_encoder::BlockType::Empty);
                }
                sequences().release(
                    out,
                    handle,
                    ty,
                    store.and_then(|s| s.strings.as_ref()),
                    temp,
                );
                if optional {
                    out.end();
                }
            } else if matches!(inst.inputs[i].ty, Type::Record(_) | Type::Optional(_)) {
                frame.visit_strings(inst.inputs[i], |local| strings().release(out, local));
            }
        };
        match inst.op {
            Op::NewSequence | Op::Sequence { .. } => {
                sequences().lower(
                    out,
                    inst,
                    frame,
                    temp,
                    store.and_then(|s| s.strings.as_ref()),
                );
                continue;
            }
            Op::Variant { tag, .. } => {
                let result = inst.outputs[0];
                out.i32_const(tag as i32).local_set(result.id as u32);
                let mut payload = inst.inputs.iter().flat_map(|&v| frame.locals(v));
                for dst in frame.locals(result).skip(1) {
                    if let Some(src) = payload.next() {
                        out.local_get(src);
                    } else {
                        out.i32_const(0);
                    }
                    out.local_set(dst);
                }
                continue;
            }
            Op::VariantTag { tag, .. } => {
                out.local_get(arg(0)).i32_const(tag as i32).i32_eq();
                flag(out);
            }
            Op::VariantPayload { .. } => {
                let payload = inst.outputs.iter().flat_map(|&v| frame.locals(v));
                for (src, dst) in frame.locals(inst.inputs[0]).skip(1).zip(payload) {
                    out.local_get(src).local_set(dst);
                }
                continue;
            }
            Op::Pack => {
                frame.pack(out, &inst.inputs, inst.outputs[0]);
                continue;
            }
            Op::Field { field, .. } => {
                frame.project(out, inst.inputs[0], field, &inst.outputs, |out, local| {
                    strings().release(out, local)
                });
                continue;
            }
            Op::Binding(binding) => {
                store
                    .expect("checked binding")
                    .bindings
                    .call(out, binding, &inst.inputs)?
            }
            Op::Clone if inst.inputs[0].ty == Type::Image => {
                store
                    .expect("checked Image clone")
                    .bindings
                    .clone_image(out, arg(0));
            }
            Op::Text(text) => strings().literal(out, text),
            Op::Utf8Prefix => strings().prefix(out, arg(0), arg(1)),
            Op::MakeString => strings().extend(out, None, arg(0)),
            Op::Clone if inst.inputs[0].ty == Type::String => strings().extend(out, None, arg(0)),
            Op::Append | Op::Push => {
                strings().extend(out, Some(arg(0)), arg(1));
                if inst.op == Op::Push {
                    out.drop();
                }
            }
            Op::Integer(n) => {
                out.i32_const(n);
            }
            Op::Begin { .. } => {
                // Branching to the block exits. Branching to the loop repeats.
                out.block(BlockType::Empty).loop_(BlockType::Empty);
                continue;
            }
            Op::LoopTest { until, .. } => {
                out.local_get(arg(0));
                if !until {
                    out.i32_eqz();
                }
                out.if_(BlockType::Empty);
                // The test can leave both stacks different from the loop header.
                for (value, result) in inst.inputs[1..].iter().zip(&inst.outputs) {
                    frame.transfer(out, *value, *result);
                }
                out.br(2).end(); // Cross the if and loop to exit the block.
                continue;
            }
            Op::Repeat { .. } => {
                // A swap can reuse the same locals. Read all sources before
                // writing any destination, then pop in reverse order.
                for value in &inst.inputs {
                    for local in frame.locals(*value) {
                        out.local_get(local);
                    }
                }
                for dest in inst.outputs.iter().rev() {
                    for local in frame.locals(*dest).rev() {
                        out.local_set(local);
                    }
                }
                out.br(0).end().end();
                continue;
            }
            Op::If { .. } => {
                out.local_get(arg(0)).if_(BlockType::Empty);
                continue;
            }
            Op::Else { .. } | Op::Then => {
                // Each arm ends with its own inputs and the same fresh join IDs.
                // Write them before closing the arm, including return-stack values.
                for (input, result) in inst.inputs.iter().zip(&inst.outputs) {
                    frame.transfer(out, *input, *result);
                }
                if matches!(inst.op, Op::Else { .. }) {
                    out.else_();
                } else {
                    out.end();
                }
                continue;
            }
            Op::Emit | Op::Cr | Op::Print => {
                let helpers = output.expect("output instruction in an emitted body");
                match inst.op {
                    Op::Emit => out.local_get(arg(0)).call(helpers.emit),
                    Op::Print => out.local_get(arg(0)).call(helpers.number),
                    _ => out.i32_const(10).call(helpers.byte),
                };
            }
            Op::Depth => depth(out, base, inst.prefix_len),
            Op::Call(id) => {
                frame.send(out, &inst.inputs);
                call(out, callees, id, &inst.inputs, Some(base), inst.prefix_len)?;
                frame.receive(out, &inst.outputs);
            }
            Op::Quote(id) => {
                // A token carries the checked target ID. Its type names the
                // effect shared by compatible targets, not the chosen word.
                out.i32_const(id as i32);
            }
            Op::Join if matches!(inst.inputs[0].ty, Type::Task(_)) => {
                scheduler.expect("checked task").join(out);
                frame.transfer(out, inst.inputs[0], inst.outputs[0]);
                continue;
            }
            Op::Channel | Op::Send | Op::Recv | Op::Close | Op::Join => {
                store
                    .and_then(|s| s.channels.as_ref())
                    .expect("checked channel")
                    .lower(out, scheduler.expect("checked task"), frame, inst);
                continue;
            }
            Op::Execute | Op::Spawn => {
                let (token, inputs) = inst.inputs.split_last().unwrap();
                let worker = (inst.op == Op::Spawn).then(|| scheduler.expect("checked task"));
                if let Some(tasks) = worker {
                    tasks.transfer(out, frame, inputs[0]);
                    tasks.reserve(out);
                }
                let base = worker.is_none().then_some(base);
                let result = if inst.outputs.is_empty() {
                    BlockType::Empty
                } else {
                    BlockType::Result(ValType::I32)
                };
                frame.send(out, inputs);
                out.block(result);
                for id in quoted_targets(word, token.ty) {
                    out.local_get(token.id as u32).i32_const(id as i32).i32_eq();
                    out.if_(BlockType::Empty);
                    call(out, callees, id, inputs, base, inst.prefix_len)?;
                    out.br(1).end(); // Deliver the selected result to the block.
                }
                out.unreachable().end();
                frame.receive(out, &inst.outputs);
                if let Some(tasks) = worker {
                    let handle = inst.outputs[0];
                    out.local_set(handle.id as u32);
                    tasks.transfer(out, frame, handle);
                    continue;
                }
            }
            // Moves only change which IDs the next instruction uses.
            Op::Swap | Op::ToReturn | Op::FromReturn => continue,
            Op::ContractCheck { .. } => {
                let (site, call) = sites.expect("instrumented word");
                out.local_get(arg(0))
                    .i32_eqz()
                    .if_(BlockType::Empty)
                    .i32_const(inst.span.start as i32 + 1)
                    .global_set(site)
                    .local_get(caller)
                    .global_set(call)
                    .unreachable()
                    .end();
                continue;
            }
            Op::Drop => release(out, 0),
            Op::ContractStart => continue,
            Op::ReadSlot { .. } | Op::Dup | Op::PeekReturn | Op::Borrow | Op::BorrowMut => {
                frame.transfer(out, inst.inputs[0], *inst.outputs.last().unwrap());
                continue;
            }
            Op::Stack(rule) => {
                for &i in rule.discard {
                    release(out, i);
                }
                for (&i, result) in rule.copy.iter().zip(&inst.outputs[rule.keep.len()..]) {
                    frame.transfer(out, inst.inputs[i], *result);
                }
                continue;
            }
            Op::Add | Op::Multiply => {
                out.local_get(arg(0)).local_get(arg(1));
                if inst.op == Op::Add {
                    out.i32_add();
                } else {
                    out.i32_mul();
                }
            }
            Op::Unary(op) => unary(out, op, arg(0)),
            Op::Binary(op @ (Binary::LeftShift | Binary::RightShift))
                if site.immediate.is_some() =>
            {
                out.local_get(arg(0)).i32_const(site.immediate.unwrap());
                if op == Binary::LeftShift {
                    out.i32_shl();
                } else {
                    out.i32_shr_u();
                }
            }
            Op::Binary(op) => binary(out, op, arg(0), arg(1)),
            Op::Within => {
                out.local_get(arg(0)).local_get(arg(1)).i32_sub();
                out.local_get(arg(2)).local_get(arg(1)).i32_sub();
                out.i32_lt_u();
                flag(out);
            }
            Op::Divide { scaled, result } => {
                // Use i64 even for ordinary division. MIN / -1 must wrap, not trap.
                for (i, value) in inst.outputs.iter().enumerate() {
                    out.local_get(arg(0)).i64_extend_i32_s();
                    if scaled {
                        out.local_get(arg(1)).i64_extend_i32_s().i64_mul();
                    }
                    if let Some(n) = site.immediate {
                        out.i32_const(n);
                    } else {
                        out.local_get(arg(if scaled { 2 } else { 1 }));
                    }
                    out.i64_extend_i32_s();
                    if result == Division::Remainder || (result == Division::Both && i == 0) {
                        out.i64_rem_s();
                    } else {
                        out.i64_div_s();
                    }
                    out.i32_wrap_i64().local_set(value.id as u32);
                }
                continue;
            }
            op => store
                .ok_or_else(|| format!("operation {op:?}"))?
                .lower(op, arg, out)?,
        }
        if let Some(value) = inst.outputs.last() {
            out.local_set(value.id as u32);
        }
    }
    if let Some(value) = word.output {
        frame.send(out, word.output.as_slice());
        out.local_get(value.id as u32);
    }
    Ok(())
}

fn call(
    out: &mut InstructionSink<'_>,
    callees: &[Option<Callee>],
    id: usize,
    inputs: &[Value],
    base: Option<u32>,
    prefix: usize,
) -> Result<(), String> {
    let Some(Some(target)) = callees.get(id) else {
        return Err(format!("call to non-emitted word {id}"));
    };
    for input in inputs {
        out.local_get(input.id as u32);
    }
    if target.needs_depth {
        if let Some(base) = base {
            depth(out, base, prefix);
        } else {
            // A worker starts a private stack with just the input argument.
            out.i32_const(0);
        }
    }
    out.call(target.function);
    Ok(())
}

// The checker counts local data below the operands, excluding saved values.
fn depth(out: &mut InstructionSink<'_>, base: u32, prefix: usize) {
    out.local_get(base);
    if prefix != 0 {
        out.i32_const(prefix as i32).i32_add();
    }
}

// Wasm comparisons produce 1 for true. kforth flags have every bit set.
fn flag(out: &mut InstructionSink<'_>) {
    out.i32_const(-1).i32_mul();
}

fn compare(out: &mut InstructionSink<'_>, op: Comparison) {
    match op {
        Comparison::Equal => out.i32_eq(),
        Comparison::NotEqual => out.i32_ne(),
        Comparison::Less => out.i32_lt_s(),
        Comparison::LessEqual => out.i32_le_s(),
        Comparison::Greater => out.i32_gt_s(),
        Comparison::GreaterEqual => out.i32_ge_s(),
    };
    flag(out);
}

fn unary(out: &mut InstructionSink<'_>, op: Unary, a: u32) {
    match op {
        Unary::Offset(n) => {
            out.local_get(a).i32_const(n).i32_add();
        }
        Unary::Double => {
            out.local_get(a).i32_const(1).i32_shl();
        }
        Unary::Half => {
            out.local_get(a).i32_const(1).i32_shr_s();
        }
        Unary::Negate => {
            out.i32_const(0).local_get(a).i32_sub();
        }
        Unary::Invert => {
            out.local_get(a).i32_const(-1).i32_xor();
        }
        Unary::Abs => {
            out.i32_const(0).local_get(a).i32_sub().local_get(a);
            out.local_get(a).i32_const(0).i32_lt_s().select();
        }
        Unary::Zero(cmp) => {
            out.local_get(a).i32_const(0);
            compare(out, cmp);
        }
    };
}

fn binary(out: &mut InstructionSink<'_>, op: Binary, a: u32, b: u32) {
    out.local_get(a).local_get(b);
    match op {
        Binary::Subtract => {
            out.i32_sub();
        }
        Binary::And => {
            out.i32_and();
        }
        Binary::Or => {
            out.i32_or();
        }
        Binary::Xor => {
            out.i32_xor();
        }
        Binary::Compare(cmp) => compare(out, cmp),
        Binary::UnsignedLess | Binary::UnsignedGreater => {
            if op == Binary::UnsignedLess {
                out.i32_lt_u();
            } else {
                out.i32_gt_u();
            }
            flag(out);
        }
        Binary::Min | Binary::Max => {
            out.local_get(a).local_get(b);
            if op == Binary::Min {
                out.i32_lt_s();
            } else {
                out.i32_gt_s();
            }
            out.select();
        }
        Binary::LeftShift | Binary::RightShift => {
            // Wasm masks shift counts. Reject both negative and excessive counts.
            out.local_get(b)
                .i32_const(32)
                .i32_ge_u()
                .if_(BlockType::Empty)
                .unreachable()
                .end();
            if op == Binary::LeftShift {
                out.i32_shl();
            } else {
                out.i32_shr_u();
            }
        }
    };
}
