//! Stable homes for checked values, followed by a reusable parallel-copy / call area.
use crate::checker::{Value, Word};
use std::fmt::Write;

pub(super) struct Frame {
    pub scratch: usize,
    bytes: usize,
}

impl Frame {
    pub fn new(word: &Word<'_>) -> Self {
        let scratch = word
            .inputs
            .iter()
            .chain(
                word.instructions
                    .iter()
                    .flat_map(|i| i.inputs.iter().chain(&i.outputs)),
            )
            .map(|v| v.id + 1)
            .max()
            .unwrap_or(0);
        let width = word
            .instructions
            .iter()
            .map(|i| i.inputs.len().max(i.outputs.len()))
            .max()
            .unwrap_or(0)
            .max(1);
        // Above the slot areas, save ctx, result pointer and hidden caller depth.
        let bytes = ((scratch + width) * 4 + 24).next_multiple_of(16);
        Self { scratch, bytes }
    }

    pub fn enter(&self, out: &mut String, args: &[Value]) {
        out.push_str(" stp x29, x30, [sp, #-16]!\n mov x29, sp\n");
        // Touch each 4 KiB increment so a wide source word cannot skip the stack guard.
        for _ in 0..self.bytes / 4096 {
            out.push_str(" sub sp, sp, #1, lsl #12\n str wzr, [sp]\n");
        }
        writeln!(
            out,
            " sub sp, sp, #{}\n stp x0, x2, [x29, #-16]\n stur w3, [x29, #-20]",
            self.bytes % 4096
        )
        .unwrap();
        for (index, arg) in args.iter().enumerate() {
            access(out, "ldr", 9, "x1", index);
            store(out, 9, arg.id);
        }
    }

    pub fn parallel_copy(&self, out: &mut String, inputs: &[Value], outputs: &[Value]) {
        debug_assert_eq!(inputs.len(), outputs.len());
        for (index, input) in inputs.iter().enumerate() {
            load(out, 9, input.id);
            store(out, 9, self.scratch + index);
        }
        for (index, output) in outputs.iter().enumerate() {
            load(out, 9, self.scratch + index);
            store(out, 9, output.id);
        }
    }
}

pub(super) fn constant(out: &mut String, reg: u8, n: u32) {
    writeln!(out, " movz w{reg}, #{}", n & 65535).unwrap();
    if n >> 16 != 0 {
        writeln!(out, " movk w{reg}, #{}, lsl #16", n >> 16).unwrap();
    }
}

pub(super) fn address(out: &mut String, reg: u8, slot: usize) {
    constant(out, reg, (slot * 4) as u32);
    writeln!(out, " add x{reg}, sp, x{reg}").unwrap();
}

pub(super) fn access(out: &mut String, op: &str, reg: u8, base: &str, slot: usize) {
    if slot < 4096 {
        writeln!(out, " {op} w{reg}, [{base}, #{}]", slot * 4).unwrap();
    } else {
        constant(out, 15, (slot * 4) as u32);
        writeln!(out, " {op} w{reg}, [{base}, x15]").unwrap();
    }
}

pub(super) fn load(out: &mut String, reg: u8, slot: usize) {
    access(out, "ldr", reg, "sp", slot);
}
pub(super) fn store(out: &mut String, reg: u8, slot: usize) {
    access(out, "str", reg, "sp", slot);
}
