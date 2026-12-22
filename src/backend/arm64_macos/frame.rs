//! Stable homes for checked values, followed by a reusable parallel-copy / call area.
use super::Assembly;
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

    pub fn enter(&self, out: &mut Assembly, args: &[Value]) {
        if out.x86() {
            out.push_str(" push rbp\n mov rbp,rsp\n");
            for _ in 0..self.bytes / 4096 {
                out.push_str(" sub rsp,4096\n mov DWORD PTR [rsp],0\n");
            }
            writeln!(
                out,
                " sub rsp,{}\n mov [rbp-16],rdi\n mov [rbp-8],rdx\n mov [rbp-20],ecx",
                self.bytes % 4096
            )
            .unwrap();
        } else {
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
        }
        for (index, arg) in args.iter().enumerate() {
            access(out, "ldr", 9, "x1", index);
            store(out, 9, arg.id);
        }
    }

    pub fn parallel_copy(&self, out: &mut Assembly, inputs: &[Value], outputs: &[Value]) {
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

// Scratch 9..11 and outgoing ABI arguments 1..6. Argument 6 is staged for a stack call.
fn x86_reg(reg: u8) -> &'static str {
    match reg {
        0 => "edi",
        1 => "esi",
        2 => "edx",
        3 => "ecx",
        4 => "r8d",
        5 => "r9d",
        6 => "r11d",
        9 => "eax",
        10 => "r10d",
        11 => "r11d",
        _ => unreachable!("invalid scalar register"),
    }
}

pub(super) fn constant(out: &mut Assembly, reg: u8, n: u32) {
    if out.x86() {
        writeln!(out, " mov {},{n}", x86_reg(reg)).unwrap();
        return;
    }
    writeln!(out, " movz w{reg}, #{}", n & 65535).unwrap();
    if n >> 16 != 0 {
        writeln!(out, " movk w{reg}, #{}, lsl #16", n >> 16).unwrap();
    }
}

pub(super) fn address(out: &mut Assembly, reg: u8, slot: usize) {
    if out.x86() {
        let dest = match reg {
            1 => "rsi",
            2 => "rdx",
            3 => "rcx",
            _ => unreachable!(),
        };
        writeln!(out, " lea {dest},[rsp+{}]", slot * 4).unwrap();
        return;
    }
    constant(out, reg, (slot * 4) as u32);
    writeln!(out, " add x{reg}, sp, x{reg}").unwrap();
}

pub(super) fn access(out: &mut Assembly, op: &str, reg: u8, base: &str, slot: usize) {
    if out.x86() {
        let reg = x86_reg(reg);
        let base = match base {
            "sp" => "rsp",
            "x1" => "rsi",
            "x2" => "rdx",
            _ => unreachable!(),
        };
        let offset = slot * 4;
        if op == "ldr" {
            writeln!(out, " mov {reg},[{base}+{offset}]").unwrap();
        } else {
            writeln!(out, " mov [{base}+{offset}],{reg}").unwrap();
        }
        return;
    }
    if slot < 4096 {
        writeln!(out, " {op} w{reg}, [{base}, #{}]", slot * 4).unwrap();
    } else {
        constant(out, 15, (slot * 4) as u32);
        writeln!(out, " {op} w{reg}, [{base}, x15]").unwrap();
    }
}

pub(super) fn load(out: &mut Assembly, reg: u8, slot: usize) {
    access(out, "ldr", reg, "sp", slot);
}
pub(super) fn store(out: &mut Assembly, reg: u8, slot: usize) {
    access(out, "str", reg, "sp", slot);
}
