//! Static program data and calls into the versioned, context-owned resource runtime.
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
    pub fn descriptors(&self, out: &mut String, words: &[Word<'_>]) {
        let (cells, buffers) = super::super::storage_declarations(words);
        out.push_str(".section __TEXT,__const\n");
        for (name, values) in [("cell", cells), ("buffer", buffers)] {
            writeln!(out,".p2align 3\n.globl _kf_{name}_count\n_kf_{name}_count: .quad {}\n.globl _kf_{name}s\n_kf_{name}s:",values.len()).unwrap();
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
        writeln!(
            out,
            ".p2align 3\n.globl _kf_literal_count\n_kf_literal_count: .quad {}",
            ordered.len()
        )
        .unwrap();
        out.push_str(
            ".section __DATA_CONST,__const\n.p2align 3\n.globl _kf_literals\n_kf_literals:\n",
        );
        for (&text, id) in ordered {
            writeln!(out, " .quad Ltext{id}, {}", text.len()).unwrap();
        }
        // Give even an empty table a valid aligned address.
        out.push_str(" .quad 0\n");
    }
}

pub(super) fn helper(out: &mut String, name: &str, byte: usize, word: usize) {
    out.push_str(" ldur x0, [x29, #-16]\n ldr x0, [x0]\n");
    writeln!(
        out,
        " bl _kf_{name}_v1\n tbz x0, #63, 1f\n ldur x0, [x29, #-16]"
    )
    .unwrap();
    constant(out, 1, byte as u32);
    writeln!(
        out,
        " bl _kf_resource_failed\n b Lreturn{word}\n1:\n mov w9, w0"
    )
    .unwrap();
}

pub(super) fn release(out: &mut String, value: Value, byte: usize, word: usize) {
    if value.ty.resource().is_some() {
        load(out, 1, value.id);
        helper(out, "drop", byte, word);
    }
}

pub(super) fn lower(out: &mut String, inst: &Instruction<'_>, word: usize) -> bool {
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
