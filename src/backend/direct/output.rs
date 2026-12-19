//! Optional Wasm MVP helpers for the same output ABI as generated Rust.
use super::declare;
use crate::runtime::output::OUTPUT_LIMIT;
use wasm_encoder::{
    BlockType, CodeSection, ConstExpr, ExportKind, ExportSection, Function, FunctionSection,
    GlobalSection, GlobalType, InstructionSink, MemArg, MemorySection, MemoryType, Module,
    TypeSection, ValType,
};

// Reserve byte zero for a null pointer. The two lengths live in private globals.
const BASE: i32 = 1;
const WRITTEN: u32 = 0;
const PUBLISHED: u32 = 1;

pub(super) fn storage(module: &mut Module) {
    const { assert!(BASE as usize + OUTPUT_LIMIT <= 65536) };
    let mut memory = MemorySection::new();
    memory.memory(MemoryType {
        minimum: 1,
        maximum: None,
        memory64: false,
        shared: false,
        page_size_log2: None,
    });
    let mut globals = GlobalSection::new();
    let length = GlobalType {
        val_type: ValType::I32,
        mutable: true,
        shared: false,
    };
    globals.global(length, &ConstExpr::i32_const(0));
    globals.global(length, &ConstExpr::i32_const(0));
    module.section(&memory).section(&globals);
}

pub(super) fn start(out: &mut InstructionSink<'_>) {
    // A previous trap can leave an interrupted write. Invalidate both lengths.
    out.i32_const(0).global_set(PUBLISHED);
    out.i32_const(0).global_set(WRITTEN);
}

pub(super) fn finish(out: &mut InstructionSink<'_>) {
    // Leave the program's optional result beneath this copy on the operand stack.
    out.global_get(WRITTEN).global_set(PUBLISHED);
}

#[derive(Clone, Copy)]
pub(super) struct Helpers {
    pub byte: u32,
    pub emit: u32,
    pub number: u32,
}

pub(super) fn helpers(
    types: &mut TypeSection,
    funcs: &mut FunctionSection,
    code: &mut CodeSection,
    exports: &mut ExportSection,
) -> Helpers {
    let byte = declare(types, funcs, 1, false);
    let emit = declare(types, funcs, 1, false);
    let digits = declare(types, funcs, 1, false);
    let number = declare(types, funcs, 1, false);
    let ptr = declare(types, funcs, 0, true);
    let len = declare(types, funcs, 0, true);

    let mut append = Function::new([]);
    let out = &mut append.instructions();
    out.global_get(WRITTEN)
        .i32_const(OUTPUT_LIMIT as i32)
        .i32_ge_u();
    out.if_(BlockType::Empty).unreachable().end();
    out.global_get(WRITTEN).local_get(0).i32_store8(MemArg {
        offset: BASE as u64,
        align: 0,
        memory_index: 0,
    });
    out.global_get(WRITTEN)
        .i32_const(1)
        .i32_add()
        .global_set(WRITTEN);
    out.end();
    code.function(&append);
    code.function(&scalar(byte));

    // Recurse on the unsigned quotient, at most ten digits for any i32 magnitude.
    let mut decimal = Function::new([]);
    let out = &mut decimal.instructions();
    out.local_get(0)
        .i32_const(10)
        .i32_ge_u()
        .if_(BlockType::Empty);
    out.local_get(0).i32_const(10).i32_div_u().call(digits);
    out.end();
    out.local_get(0).i32_const(10).i32_rem_u();
    out.i32_const(48).i32_add().call(byte).end();
    code.function(&decimal);

    let mut print = Function::new([]);
    let out = &mut print.instructions();
    out.local_get(0)
        .i32_const(0)
        .i32_lt_s()
        .if_(BlockType::Empty);
    out.i32_const(45).call(byte);
    // Wrapping negation also produces the unsigned magnitude of i32::MIN.
    out.i32_const(0).local_get(0).i32_sub().local_set(0);
    out.end();
    out.local_get(0).call(digits);
    out.i32_const(32).call(byte).end();
    code.function(&print);

    let mut pointer = Function::new([]);
    pointer
        .instructions()
        .i32_const(BASE)
        .i32_const(0)
        .global_get(PUBLISHED)
        .select()
        .end();
    code.function(&pointer);
    let mut length = Function::new([]);
    length.instructions().global_get(PUBLISHED).end();
    code.function(&length);

    exports.export("memory", ExportKind::Memory, 0);
    exports.export("__kf_output_ptr", ExportKind::Func, ptr);
    exports.export("__kf_output_len", ExportKind::Func, len);
    Helpers { byte, emit, number }
}

fn scalar(byte: u32) -> Function {
    let mut f = Function::new([]);
    let out = &mut f.instructions();
    // Unsigned comparison catches negative inputs too. Exclude UTF-16 surrogates.
    out.local_get(0).i32_const(0x10ffff).i32_gt_u();
    out.local_get(0).i32_const(0xd800).i32_sub();
    out.i32_const(0x800).i32_lt_u().i32_or();
    out.if_(BlockType::Empty).unreachable().end();
    // Generate the shortest encoding. Each continuation carries six bits.
    for (max, prefix, extra) in [
        (0x7f, 0, 0),
        (0x7ff, 0xc0, 1),
        (0xffff, 0xe0, 2),
        (0x10ffff, 0xf0, 3),
    ] {
        out.local_get(0)
            .i32_const(max)
            .i32_le_u()
            .if_(BlockType::Empty);
        out.local_get(0);
        if extra != 0 {
            out.i32_const(extra * 6)
                .i32_shr_u()
                .i32_const(prefix)
                .i32_or();
        }
        out.call(byte);
        for i in (0..extra).rev() {
            out.local_get(0).i32_const(i * 6).i32_shr_u();
            out.i32_const(0x3f)
                .i32_and()
                .i32_const(0x80)
                .i32_or()
                .call(byte);
        }
        out.return_().end();
    }
    out.end();
    f
}
