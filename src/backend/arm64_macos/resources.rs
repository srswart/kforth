//! Static program data and calls into the versioned, context-owned resource runtime.
use super::Assembly;
use super::frame::{constant, load};
use crate::checker::{Instruction, Op, Value, Word};
use crate::syntax::Type;
use std::{collections::BTreeMap, fmt::Write};

#[derive(Default)]
pub(super) struct Literals<'a>(BTreeMap<&'a str, usize>);

impl<'a> Literals<'a> {
    pub fn intern(&mut self, text: &'a str) -> usize {
        let next = self.0.len();
        *self.0.entry(text).or_insert(next)
    }
    pub fn descriptors(&self, out: &mut Assembly, words: &[Word<'_>]) {
        let (cells, buffers) = super::super::storage_declarations(words);
        out.data(false);
        for (name, values) in [("cell", cells), ("buffer", buffers)] {
            out.push_str(".p2align 3\n");
            out.global(&format!("kf_{name}_count"));
            writeln!(out, " .quad {}", values.len()).unwrap();
            out.global(&format!("kf_{name}s"));
            for n in values {
                writeln!(out, " .long {n}").unwrap();
            }
        }
        let mut ordered: Vec<_> = self.0.iter().collect();
        ordered.sort_by_key(|(_, index)| **index);
        for (text, id) in &ordered {
            writeln!(out, "Ltext{id}:").unwrap();
            for bytes in text.as_bytes().chunks(24) {
                let encoded = bytes
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join(",");
                writeln!(out, " .byte {encoded}").unwrap();
            }
            out.push_str(" .byte 0\n");
        }
        out.push_str(".p2align 3\n");
        out.global("kf_literal_count");
        writeln!(out, " .quad {}", ordered.len()).unwrap();
        out.data(true);
        out.push_str(".p2align 3\n");
        out.global("kf_literals");
        for (&text, id) in ordered {
            writeln!(out, " .quad Ltext{id}, {}", text.len()).unwrap();
        }
        // Give even an empty table a valid aligned address.
        out.push_str(" .quad 0\n");
    }
}

pub(super) fn helper(out: &mut Assembly, name: &str, byte: usize, word: usize) {
    out.context();
    out.isa(" ldr x0, [x0]\n", " mov rdi,[rdi]\n");
    // The spawn site's source offset is the seventh integer argument on System V.
    let stack_arg = out.x86() && name == "spawn";
    if stack_arg {
        out.push_str(" sub rsp,16\n mov [rsp],r11\n");
    }
    out.call(&format!("kf_{name}_v1"));
    if stack_arg {
        out.push_str(" add rsp,16\n");
    }
    out.isa(" tbz x0, #63, 1f\n", " test rax,rax\n jns 1f\n");
    out.context();
    constant(out, 1, byte as u32);
    out.call("kf_resource_failed");
    out.jump(&format!("Lreturn{word}"));
    out.isa("1:\n mov w9, w0\n", "1:\n");
}

pub(super) fn release(out: &mut Assembly, value: Value, byte: usize, word: usize) {
    if value.ty.resource().is_some() {
        load(out, 1, value.id);
        helper(out, "drop", byte, word);
    }
}

pub(super) fn lower(out: &mut Assembly, inst: &Instruction<'_>, word: usize) -> bool {
    let name = match inst.op {
        Op::Clone if inst.inputs[0].ty == Type::Image => "image_clone",
        Op::Binding(binding) => {
            use crate::bindings::{ImageOp, Operation};
            match binding.op {
                Operation::Crc32 => "crc32",
                Operation::Image(op) => match op {
                    ImageOp::Sample => "sample",
                    ImageOp::Width => "width",
                    ImageOp::Height => "height",
                    ImageOp::Red => "red",
                    ImageOp::Grayscale => "grayscale",
                    ImageOp::Invert => "invert",
                },
            }
        }
        Op::Buffer => "buffer",
        Op::BufferLen => "buffer_len",
        Op::ReadByte => "read",
        Op::WriteByte => "write",
        Op::ByteSpan => "span",
        Op::CopyBytes => "copy",
        Op::Fetch => "fetch",
        Op::Store => "store",
        Op::TakeBuffer => "take",
        Op::PutBuffer => "put",
        Op::MakeString => "string",
        Op::Append | Op::Push => "append",
        Op::Len => "text_len",
        Op::Utf8Prefix => "prefix",
        Op::Utf8Byte => "utf8_byte",
        Op::Utf8Bytes => "utf8_bytes",
        Op::Clone if inst.inputs[0].ty == Type::String => "clone_text",
        Op::Clone if inst.inputs[0].ty == Type::Buffer => "clone_buffer",
        _ => return false,
    };
    for (i, value) in inst.inputs.iter().enumerate() {
        load(out, 1 + i as u8, value.id);
    }
    helper(out, name, inst.span.start, word);
    true
}
