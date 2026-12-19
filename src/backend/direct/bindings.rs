//! Portable implementations of the closed registry. See docs/tech-direction/rust-bindings.md.
use super::storage::{Storage, mem, trap_if};
use super::{Value, declare, global};
use crate::backend::dependencies::Dependencies;
use crate::bindings::{Binding, Image, ImageOp, Operation};
use crate::runtime::IMAGE_WORK_LIMIT;
use wasm_encoder::{
    BlockType, CodeSection, Function, FunctionSection, GlobalSection, InstructionSink, TypeSection,
    ValType,
};

// Only sample creates an image in compiled code. All subsequent operations
// preserve its dimensions, so the handle can be the address of its RGBA8 bytes.
const EDGE: i32 = Image::SAMPLE_SIZE as i32;
const BYTES: i32 = EDGE * EDGE * 4;

#[derive(Default)]
pub(super) struct Helpers {
    functions: Vec<(&'static Binding, u32)>,
    clone_image: Option<u32>,
    remaining: Option<u32>,
}

impl Helpers {
    pub fn build(
        deps: &Dependencies,
        store: &mut Storage<'_>,
        types: &mut TypeSection,
        funcs: &mut FunctionSection,
        code: &mut CodeSection,
        globals: &mut GlobalSection,
    ) -> Result<Self, String> {
        use ImageOp::*;
        let mut helpers = Self::default();
        let mut meter = || *helpers.remaining.get_or_insert_with(|| global(globals, 0));
        for &op in &deps.operations {
            let binding = crate::bindings::all()
                .find(|b| b.op == op)
                .ok_or_else(|| format!("wasm-direct: unapproved binding {op:?}"))?;
            let body = match op {
                Operation::Crc32 => crc32(store.strings.as_ref().unwrap().charge),
                Operation::Image(Sample) => sample(meter(), store.reserve(types, funcs, code)),
                Operation::Image(Grayscale) => filter(meter(), true),
                Operation::Image(Invert) => filter(meter(), false),
                Operation::Image(Width | Height) => {
                    let mut f = Function::new([]);
                    f.instructions().i32_const(EDGE).end();
                    f
                }
                Operation::Image(Red) => red(),
            };
            let index = declare(types, funcs, binding.inputs.len(), binding.output.is_some());
            code.function(&body);
            helpers.functions.push((binding, index));
        }
        if deps.clone_image {
            let reserve = store.reserve(types, funcs, code);
            helpers.clone_image = Some(declare(types, funcs, 1, true));
            code.function(&clone_image(meter(), reserve, store.copy));
        }
        Ok(helpers)
    }

    pub fn start(&self, out: &mut InstructionSink<'_>) {
        if let Some(remaining) = self.remaining {
            out.i32_const(IMAGE_WORK_LIMIT as i32).global_set(remaining);
        }
    }

    pub fn call(
        &self,
        out: &mut InstructionSink<'_>,
        binding: &Binding,
        args: &[Value],
    ) -> Result<(), String> {
        let Some((_, index)) = self.functions.iter().find(|(b, _)| *b == binding) else {
            return Err(format!("unapproved binding `{}`", binding.name));
        };
        for arg in args {
            out.local_get(arg.id as u32);
        }
        out.call(*index);
        Ok(())
    }

    pub fn clone_image(&self, out: &mut InstructionSink<'_>, source: u32) {
        out.local_get(source)
            .call(self.clone_image.expect("checked Image clone"));
    }
}

// CRC-32/ISO-HDLC. Read exactly the live UTF-8 prefix of the borrowed string.
// Shift right for reflected input. Wasm i32 preserves all bits of the result.
fn crc32(charge: u32) -> Function {
    const PTR: u32 = 1;
    const LEFT: u32 = 2;
    const CRC: u32 = 3;
    let spec = crc::CRC_32_ISO_HDLC;
    let mut f = Function::new([(3, ValType::I32)]);
    let out = &mut f.instructions();
    out.local_get(0)
        .i32_load(mem(0))
        .local_tee(LEFT)
        .call(charge);
    out.local_get(0).i32_load(mem(4)).local_set(PTR);
    out.i32_const(spec.init as i32).local_set(CRC);
    out.block(BlockType::Empty).loop_(BlockType::Empty);
    out.local_get(LEFT).i32_eqz().br_if(1);
    out.local_get(CRC)
        .local_get(PTR)
        .i32_load8_u(mem(0))
        .i32_xor()
        .local_set(CRC);
    for _ in 0..8 {
        out.local_get(CRC).i32_const(1).i32_shr_u();
        out.local_get(CRC).i32_const(1).i32_and();
        out.i32_const(spec.poly.reverse_bits() as i32).i32_mul();
        out.i32_xor().local_set(CRC);
    }
    out.local_get(PTR).i32_const(1).i32_add().local_set(PTR);
    out.local_get(LEFT).i32_const(1).i32_sub().local_set(LEFT);
    out.br(0).end().end();
    out.local_get(CRC)
        .i32_const(spec.xorout as i32)
        .i32_xor()
        .end();
    f
}

fn charge_image(out: &mut InstructionSink<'_>, remaining: u32) {
    out.global_get(remaining).i32_const(BYTES).i32_lt_u();
    trap_if(out);
    out.global_get(remaining)
        .i32_const(BYTES)
        .i32_sub()
        .global_set(remaining);
}

// Fill the sample in place, with no embedded quarter-megabyte data segment.
fn sample(remaining: u32, reserve: u32) -> Function {
    const BASE: u32 = 0;
    const OFFSET: u32 = 1;
    let mut f = Function::new([(2, ValType::I32)]);
    let out = &mut f.instructions();
    charge_image(out, remaining);
    out.i32_const(BYTES).call(reserve).local_set(BASE);
    out.loop_(BlockType::Empty);
    out.local_get(BASE).local_get(OFFSET).i32_add();
    out.local_get(OFFSET).i32_const(BYTES / 2).i32_lt_u();
    out.if_(BlockType::Result(ValType::I32));
    for (index, row) in Image::QUADRANTS.as_chunks::<2>().0.iter().enumerate() {
        out.i32_const(i32::from_le_bytes(row[0]))
            .i32_const(i32::from_le_bytes(row[1]));
        out.local_get(OFFSET).i32_const(EDGE * 4).i32_rem_u();
        out.i32_const(EDGE * 2).i32_lt_u().select();
        if index == 0 {
            out.else_();
        }
    }
    out.end().i32_store(mem(0));
    out.local_get(OFFSET)
        .i32_const(4)
        .i32_add()
        .local_tee(OFFSET);
    out.i32_const(BYTES).i32_lt_u().br_if(0).end();
    out.local_get(BASE).end();
    f
}

fn clone_image(remaining: u32, reserve: u32, copy: u32) -> Function {
    let mut f = Function::new([(1, ValType::I32)]);
    let out = &mut f.instructions();
    charge_image(out, remaining);
    out.i32_const(BYTES).call(reserve).local_tee(1);
    out.local_get(0).i32_const(BYTES).call(copy);
    out.local_get(1).end();
    f
}

// Both transforms leave alpha intact. Only grayscale returns the moved owner.
fn filter(remaining: u32, grayscale: bool) -> Function {
    const PTR: u32 = 1;
    const GRAY: u32 = 2;
    let mut f = Function::new([(1 + u32::from(grayscale), ValType::I32)]);
    let out = &mut f.instructions();
    charge_image(out, remaining);
    out.local_get(0).local_set(PTR);
    out.loop_(BlockType::Empty);
    if grayscale {
        out.i32_const(128);
        for (channel, weight) in Image::GRAY_WEIGHTS.iter().enumerate() {
            out.local_get(PTR).i32_load8_u(mem(channel as u64));
            out.i32_const(*weight as i32).i32_mul().i32_add();
        }
        out.i32_const(8).i32_shr_u().local_set(GRAY);
        for channel in 0..3 {
            out.local_get(PTR).local_get(GRAY).i32_store8(mem(channel));
        }
    } else {
        out.local_get(PTR).local_get(PTR).i32_load(mem(0));
        out.i32_const(0x00ff_ffff).i32_xor().i32_store(mem(0));
    }
    out.local_get(PTR).i32_const(4).i32_add().local_tee(PTR);
    out.local_get(0)
        .i32_const(BYTES)
        .i32_add()
        .i32_lt_u()
        .br_if(0)
        .end();
    if grayscale {
        out.local_get(0);
    }
    out.end();
    f
}

fn red() -> Function {
    let mut f = Function::new([]);
    let out = &mut f.instructions();
    for coord in [1, 2] {
        out.local_get(coord).i32_const(EDGE).i32_ge_u();
        trap_if(out);
    }
    out.local_get(0).local_get(2).i32_const(EDGE).i32_mul();
    out.local_get(1).i32_add().i32_const(4).i32_mul().i32_add();
    out.i32_load8_u(mem(0)).end();
    f
}
