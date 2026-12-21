//! Canonical wasm32 list<u8>/string exchange. Private globals track live
//! input lengths. The guest arena starts beyond the live host input window.
use super::{
    byte_charge, declare, global,
    storage::{Storage, mem, trap_if},
};
use crate::{
    checker::Word,
    runtime::storage::{MAX_BUFFER, WORK},
    syntax::Type,
};
use wasm_encoder::{
    BlockType, CodeSection, ExportKind, ExportSection, Function, FunctionSection, GlobalSection,
    InstructionSink, TypeSection, ValType,
};

const SLOTS: usize = 16;
const STRIDE: i32 = MAX_BUFFER as i32;

pub(super) struct Exchange {
    base: i32,
    high: u32,
    pending: u32,
    clear: u32,
    slot: u32,
    ensure: u32,
    utf8: u32,
    charge_buffer: u32,
}

impl Exchange {
    pub fn build(
        store: &Storage,
        types: &mut TypeSection,
        funcs: &mut FunctionSection,
        code: &mut CodeSection,
        globals: &mut GlobalSection,
        exports: &mut ExportSection,
    ) -> Self {
        let base = store.arena;
        let lengths: [u32; SLOTS] = std::array::from_fn(|_| global(globals, 0));
        let high = global(globals, base);
        let total = global(globals, 0);
        let pending = global(globals, 0);
        let clear = declare(types, funcs, 0, false);
        let mut f = Function::new([]);
        for len in lengths {
            f.instructions().i32_const(0).global_set(len);
        }
        f.instructions()
            .i32_const(0)
            .global_set(total)
            .i32_const(base)
            .global_set(high)
            .end();
        code.function(&f);
        let slot = declare(types, funcs, 3, true);
        code.function(&resize_slot(base, &lengths, clear));
        let ensure = declare(types, funcs, 1, false);
        code.function(&ensure_memory(clear));
        let utf8 = declare(types, funcs, 2, false);
        code.function(&validate_utf8());
        let charge_buffer = declare(types, funcs, 1, false);
        code.function(&byte_charge(store.remaining));
        let abi = Self {
            base,
            high,
            pending,
            clear,
            slot,
            ensure,
            utf8,
            charge_buffer,
        };
        let realloc = declare(types, funcs, 4, true);
        code.function(&abi.realloc(store.copy, total));
        exports.export("cabi_realloc", ExportKind::Func, realloc);
        abi
    }

    fn record(&self) -> i32 {
        self.base - 8
    }

    pub fn ready(&self, out: &mut InstructionSink) {
        out.global_get(self.pending);
        trap_if(out);
    }

    // The high-water mark also protects staged input across unrelated scalar
    // calls. Result space can overlap staged input after lifting has finished.
    pub fn begin(&self, out: &mut InstructionSink, store: &Storage, word: &Word) {
        out.global_get(self.high);
        if word
            .output
            .is_some_and(|v| matches!(v.ty, Type::Buffer | Type::String))
        {
            let floor = self.base + STRIDE;
            out.i32_const(floor)
                .global_get(self.high)
                .i32_const(floor)
                .i32_gt_u()
                .select();
        }
        out.global_set(store.cursor);
    }

    fn realloc(&self, copy: u32, total: u32) -> Function {
        const PTR: u32 = 0;
        const OLD: u32 = 1;
        const ALIGN: u32 = 2;
        const NEW: u32 = 3;
        const END: u32 = 4;
        let mut f = Function::new([(1, ValType::I32)]);
        let out = &mut f.instructions();
        self.ready(out);
        out.local_get(ALIGN).i32_const(1).i32_ne();
        out.local_get(NEW).i32_const(STRIDE).i32_gt_u().i32_or();
        out.if_(BlockType::Empty)
            .call(self.clear)
            .unreachable()
            .end();
        out.local_get(OLD)
            .local_get(NEW)
            .i32_or()
            .i32_eqz()
            .if_(BlockType::Empty)
            .i32_const(1)
            .return_()
            .end();
        out.local_get(PTR)
            .local_get(OLD)
            .local_get(NEW)
            .call(self.slot)
            .local_set(PTR);
        out.global_get(total)
            .local_get(OLD)
            .i32_sub()
            .local_get(NEW)
            .i32_add()
            .global_set(total);
        out.global_get(total)
            .i32_const(WORK as i32)
            .i32_gt_u()
            .if_(BlockType::Empty)
            .call(self.clear)
            .unreachable()
            .end();
        out.local_get(NEW)
            .i32_eqz()
            .if_(BlockType::Empty)
            .i32_const(1)
            .return_()
            .end();
        out.local_get(PTR)
            .local_get(NEW)
            .i32_add()
            .local_tee(END)
            .call(self.ensure);
        out.local_get(END)
            .global_get(self.high)
            .i32_gt_u()
            .if_(BlockType::Empty)
            .local_get(END)
            .global_set(self.high)
            .end();
        out.local_get(NEW)
            .local_get(OLD)
            .i32_gt_u()
            .if_(BlockType::Empty);
        out.local_get(PTR)
            .local_get(OLD)
            .i32_add()
            .i32_const(0)
            .local_get(NEW)
            .local_get(OLD)
            .i32_sub()
            .call(copy)
            .end();
        out.local_get(PTR).end();
        f
    }

    pub fn inputs(&self, out: &mut InstructionSink, store: &Storage, word: &Word) {
        // Validate all allocation identities and consume the frame before any
        // conversion, charge or word execution can trap.
        let mut param = 0;
        for v in &word.inputs {
            if v.ty != Type::I32 {
                out.local_get(param + 1).if_(BlockType::Empty);
                out.local_get(param)
                    .local_get(param + 1)
                    .i32_const(0)
                    .call(self.slot)
                    .drop()
                    .end();
                param += 2;
            } else {
                param += 1;
            }
        }
        out.call(self.clear);
        param = 0;
        for v in &word.inputs {
            match v.ty {
                Type::I32 => {
                    out.local_get(param);
                    param += 1;
                }
                Type::Buffer => {
                    out.local_get(param + 1)
                        .local_get(param)
                        .call(store.allocate);
                    param += 2;
                }
                Type::String => {
                    out.local_get(param).local_get(param + 1).call(self.utf8);
                    out.i32_const(self.record())
                        .local_get(param)
                        .i32_store(mem(4));
                    out.i32_const(0)
                        .i32_const(self.record())
                        .local_get(param + 1)
                        .call(store.strings.as_ref().unwrap().extend);
                    param += 2;
                }
                _ => unreachable!("checked export shape"),
            }
        }
    }

    pub fn prepare_result(
        &self,
        out: &mut InstructionSink,
        store: &Storage,
        ty: Type,
        handle: u32,
    ) {
        out.local_set(handle);
        out.local_get(handle)
            .i32_load(mem(0))
            .i32_const(STRIDE)
            .i32_gt_u();
        trap_if(out);
        let charge = if ty == Type::Buffer {
            self.charge_buffer
        } else {
            store.strings.as_ref().unwrap().charge
        };
        out.local_get(handle).i32_load(mem(0)).call(charge);
        out.i32_const(self.base)
            .local_get(handle)
            .i32_load(mem(0))
            .i32_add()
            .call(self.ensure);
        out.i32_const(self.base)
            .local_get(handle)
            .i32_load(mem(4))
            .local_get(handle)
            .i32_load(mem(0))
            .call(store.copy);
        out.i32_const(self.record())
            .i32_const(self.base)
            .i32_store(mem(0));
        out.i32_const(self.record())
            .local_get(handle)
            .i32_load(mem(0))
            .i32_store(mem(4));
    }

    pub fn publish(&self, out: &mut InstructionSink, word: u32) {
        // Called only after the persistent-store commit has also succeeded.
        out.i32_const(word as i32 + 1)
            .global_set(self.pending)
            .i32_const(self.record());
    }

    pub fn post(
        &self,
        word: u32,
        name: &str,
        types: &mut TypeSection,
        funcs: &mut FunctionSection,
        code: &mut CodeSection,
        exports: &mut ExportSection,
    ) {
        let id = declare(types, funcs, 1, false);
        let mut f = Function::new([]);
        let out = &mut f.instructions();
        out.global_get(self.pending)
            .i32_const(word as i32 + 1)
            .i32_ne();
        out.local_get(0).i32_const(self.record()).i32_ne().i32_or();
        trap_if(out);
        out.i32_const(0).global_set(self.pending).end();
        code.function(&f);
        exports.export(&format!("cabi_post_{name}"), ExportKind::Func, id);
    }
}

// (ptr, old length, new length) -> slot address. Fixed spacing keeps live
// pointers stable on resize. Only pages reached by an allocation are grown.
fn resize_slot(base: i32, lengths: &[u32; SLOTS], clear: u32) -> Function {
    let mut f = Function::new([]);
    let out = &mut f.instructions();
    for (i, &len) in lengths.iter().enumerate() {
        let address = base + (i as i32) * STRIDE;
        out.global_get(len).local_get(1).i32_eq();
        out.local_get(1)
            .i32_eqz()
            .local_get(0)
            .i32_const(address)
            .i32_eq()
            .i32_or()
            .i32_and();
        out.if_(BlockType::Empty)
            .local_get(2)
            .global_set(len)
            .i32_const(address)
            .return_()
            .end();
    }
    out.call(clear).unreachable().end();
    f
}

fn ensure_memory(clear: u32) -> Function {
    let mut f = Function::new([(1, ValType::I32)]);
    let out = &mut f.instructions();
    out.local_get(0)
        .i32_const(65535)
        .i32_add()
        .i32_const(16)
        .i32_shr_u()
        .local_tee(1);
    out.memory_size(0).i32_gt_u().if_(BlockType::Empty);
    out.local_get(1)
        .memory_size(0)
        .i32_sub()
        .memory_grow(0)
        .i32_const(-1)
        .i32_eq();
    out.if_(BlockType::Empty)
        .call(clear)
        .unreachable()
        .end()
        .end()
        .end();
    f
}

// Validate a previously checked exchange extent. The first continuation
// bounds exclude overlong sequences, surrogates and values above U+10FFFF.
fn validate_utf8() -> Function {
    const PTR: u32 = 0;
    const LEN: u32 = 1;
    const BYTE: u32 = 2;
    const LEFT: u32 = 3;
    const LOW: u32 = 4;
    const HIGH: u32 = 5;
    let mut f = Function::new([(4, ValType::I32)]);
    let out = &mut f.instructions();
    out.block(BlockType::Empty).loop_(BlockType::Empty);
    out.local_get(LEN).i32_eqz().br_if(1);
    out.local_get(PTR).i32_load8_u(mem(0)).local_set(BYTE);
    out.local_get(LEFT).if_(BlockType::Empty);
    out.local_get(BYTE)
        .local_get(LOW)
        .i32_lt_u()
        .local_get(BYTE)
        .local_get(HIGH)
        .i32_gt_u()
        .i32_or();
    trap_if(out);
    out.local_get(LEFT).i32_const(1).i32_sub().local_set(LEFT);
    out.i32_const(0x80)
        .local_set(LOW)
        .i32_const(0xbf)
        .local_set(HIGH);
    out.else_();
    out.local_get(BYTE)
        .i32_const(0x80)
        .i32_ge_u()
        .if_(BlockType::Empty);
    out.local_get(BYTE)
        .i32_const(0xc2)
        .i32_lt_u()
        .local_get(BYTE)
        .i32_const(0xf4)
        .i32_gt_u()
        .i32_or();
    trap_if(out);
    out.i32_const(1)
        .local_get(BYTE)
        .i32_const(0xe0)
        .i32_ge_u()
        .i32_add()
        .local_get(BYTE)
        .i32_const(0xf0)
        .i32_ge_u()
        .i32_add()
        .local_set(LEFT);
    out.i32_const(0x80)
        .local_set(LOW)
        .i32_const(0xbf)
        .local_set(HIGH);
    for (lead, bound, dest) in [
        (0xe0, 0xa0, LOW),
        (0xed, 0x9f, HIGH),
        (0xf0, 0x90, LOW),
        (0xf4, 0x8f, HIGH),
    ] {
        out.local_get(BYTE)
            .i32_const(lead)
            .i32_eq()
            .if_(BlockType::Empty)
            .i32_const(bound)
            .local_set(dest)
            .end();
    }
    out.end().end();
    out.local_get(PTR).i32_const(1).i32_add().local_set(PTR);
    out.local_get(LEN)
        .i32_const(1)
        .i32_sub()
        .local_set(LEN)
        .br(0)
        .end()
        .end();
    out.local_get(LEFT);
    trap_if(out);
    out.end();
    f
}
