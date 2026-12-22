//! String owners and their temporary loans share a stable descriptor. Only
//! the payload moves on growth. No String survives the enclosing export.
use super::storage::{Storage, mem, trap_if};
use super::{Op, Type, Word, declare, global};
use crate::runtime::TEXT_WORK_LIMIT;
use std::collections::BTreeMap;
use wasm_encoder::{
    BlockType, CodeSection, ConstExpr, DataSection, Function, FunctionSection, GlobalSection,
    InstructionSink, TypeSection, ValType,
};

type Literals<'a> = BTreeMap<&'a str, i32>;

// Literal and owner handles both start with (byte count, payload address).
// Intern the bytes once, but charge each execution of the literal.
pub(super) fn literals<'a>(
    words: &[Word<'a>],
    arena: &mut u64,
    data: &mut DataSection,
) -> Result<Option<Literals<'a>>, String> {
    let mut used = false;
    let mut literals = Literals::new();
    let mut bytes = Vec::new();
    let base = *arena;
    for word in words.iter().filter(|w| w.emitted()) {
        used |= word.inputs.iter().any(|v| v.ty.base_type() == Type::String);
        for inst in &word.instructions {
            used |= inst
                .outputs
                .iter()
                .any(|v| v.ty.base_type() == Type::String);
            let Op::Text(text) = inst.op else { continue };
            if literals.contains_key(text) {
                continue;
            }
            let at = *arena;
            *arena += 8 + text.len() as u64;
            if *arena > super::storage::ARENA_LIMIT as u64 {
                return Err("wasm-direct: string literals exceed address space".into());
            }
            literals.insert(text, at as i32);
            bytes.extend((text.len() as i32).to_le_bytes());
            bytes.extend((at as i32 + 8).to_le_bytes());
            bytes.extend(text.as_bytes());
        }
    }
    if !bytes.is_empty() {
        data.active(0, &ConstExpr::i32_const(base as i32), bytes);
        used = true;
    }
    Ok(used.then_some(literals))
}

pub(super) struct Strings<'a> {
    literals: Literals<'a>,
    remaining: u32,
    free: u32,
    pub(super) charge: u32,
    pub(super) extend: u32,
}

impl<'a> Strings<'a> {
    pub fn build(
        literals: Literals<'a>,
        store: &mut Storage<'_>,
        types: &mut TypeSection,
        funcs: &mut FunctionSection,
        code: &mut CodeSection,
        globals: &mut GlobalSection,
    ) -> Self {
        let remaining = global(globals, 0);
        let free = global(globals, 0);
        let charge = declare(types, funcs, 1, false);
        code.function(&super::byte_charge(remaining));
        let reserve = store.reserve(types, funcs, code);
        let extend = declare(types, funcs, 3, true);
        code.function(&extend_string(free, charge, reserve, store.copy));
        Self {
            literals,
            remaining,
            free,
            charge,
            extend,
        }
    }

    pub fn start(&self, out: &mut InstructionSink<'_>) {
        out.i32_const(TEXT_WORK_LIMIT as i32)
            .global_set(self.remaining);
        out.i32_const(0).global_set(self.free);
    }

    pub fn literal(&self, out: &mut InstructionSink<'_>, text: &str) {
        out.i32_const(text.len() as i32).call(self.charge);
        out.i32_const(self.literals[text]);
    }

    pub fn extend(&self, out: &mut InstructionSink<'_>, owner: Option<u32>, source: u32) {
        if let Some(owner) = owner {
            out.local_get(owner);
        } else {
            out.i32_const(0);
        }
        out.local_get(source)
            .local_get(source)
            .i32_load(mem(0))
            .call(self.extend);
    }

    pub fn prefix(&self, out: &mut InstructionSink<'_>, source: u32, count: u32) {
        // Owned text is valid UTF-8. An interior cut is legal exactly when
        // the next byte is not a continuation byte (10xxxxxx).
        out.local_get(count)
            .local_get(source)
            .i32_load(mem(0))
            .i32_gt_u();
        trap_if(out);
        out.local_get(count)
            .local_get(source)
            .i32_load(mem(0))
            .i32_lt_u();
        out.if_(BlockType::Empty);
        out.local_get(source)
            .i32_load(mem(4))
            .local_get(count)
            .i32_add()
            .i32_load8_u(mem(0))
            .i32_const(0xc0)
            .i32_and()
            .i32_const(0x80)
            .i32_eq();
        trap_if(out);
        out.end();
        out.i32_const(0)
            .local_get(source)
            .local_get(count)
            .call(self.extend);
    }

    // Recycle even zero-byte owners, which cost no work. Their first field
    // becomes the next free handle until acquired again in this call.
    pub fn release(&self, out: &mut InstructionSink<'_>, local: u32) {
        // Zero is the inactive payload of None. Every live owner, even an
        // empty String, has a nonzero descriptor.
        out.local_get(local).if_(BlockType::Empty);
        out.local_get(local).global_get(self.free).i32_store(mem(0));
        out.local_get(local).global_set(self.free).end();
    }
}

// (owner or zero, source, byte count) -> owner. Copying from an owned
// source always takes a fresh destination.
fn extend_string(free: u32, charge: u32, reserve: u32, copy: u32) -> Function {
    const OWNER: u32 = 0;
    const SOURCE: u32 = 1;
    const COUNT: u32 = 2;
    const OLD: u32 = 3;
    const LEN: u32 = 4;
    const CAP: u32 = 5;
    const PTR: u32 = 6;
    let mut f = Function::new([(4, ValType::I32)]);
    let out = &mut f.instructions();
    out.local_get(COUNT).call(charge);
    out.local_get(OWNER).i32_eqz().if_(BlockType::Empty);
    out.global_get(free).if_(BlockType::Empty);
    out.global_get(free)
        .local_tee(OWNER)
        .i32_load(mem(0))
        .global_set(free);
    out.else_();
    out.i32_const(12).call(reserve).local_set(OWNER);
    out.local_get(OWNER).i64_const(0).i64_store(mem(4)); // pointer and capacity
    out.end();
    out.local_get(OWNER).i32_const(0).i32_store(mem(0));
    out.end();

    // Geometric growth keeps repeated short pushes linear. Both lengths
    // together fit the text budget, so doubling an insufficient capacity fits.
    out.local_get(OWNER).i32_load(mem(0)).local_tee(OLD);
    out.local_get(COUNT).i32_add().local_tee(LEN);
    out.local_get(OWNER)
        .i32_load(mem(8))
        .local_tee(CAP)
        .i32_gt_u();
    out.if_(BlockType::Empty);
    out.local_get(CAP).i32_const(2).i32_mul().local_tee(CAP);
    out.local_get(LEN)
        .local_get(CAP)
        .local_get(LEN)
        .i32_gt_u()
        .select();
    out.local_tee(CAP).call(reserve).local_tee(PTR);
    out.local_get(OWNER)
        .i32_load(mem(4))
        .local_get(OLD)
        .call(copy);
    out.local_get(OWNER).local_get(PTR).i32_store(mem(4));
    out.local_get(OWNER).local_get(CAP).i32_store(mem(8));
    out.end();

    out.local_get(OWNER)
        .i32_load(mem(4))
        .local_get(OLD)
        .i32_add();
    out.local_get(SOURCE).i32_load(mem(4));
    out.local_get(COUNT).call(copy);
    out.local_get(OWNER).local_get(LEN).i32_store(mem(0));
    out.local_get(OWNER).end();
    f
}
