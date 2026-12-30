//! Checked aggregates use one ABI slot. Owners move into the runtime tree at construction.
use super::Assembly;
use super::{Frame, constant, load, resources::helper, store};
use crate::{
    checker::{Instruction, Op, SequenceOp, Value},
    syntax::Type,
};

pub(super) fn copy(out: &mut Assembly, value: Value, byte: usize, word: usize) {
    if matches!(value.ty, Type::Record(_) | Type::Optional(_)) {
        load(out, 1, value.id);
        helper(out, "copy_record", byte, word);
    } else {
        load(out, 9, value.id);
    }
}

pub(super) fn lower(
    out: &mut Assembly,
    inst: &Instruction<'_>,
    frame: &Frame,
    word: usize,
) -> bool {
    let args = &inst.inputs;
    let byte = inst.span.start;
    match inst.op {
        Op::Pack | Op::Variant { .. } => {
            helper(out, "record", byte, word);
            if let Op::Variant { tag, .. } = inst.op {
                out.isa(" mov w1, w9\n", " mov esi,eax\n");
                constant(out, 2, tag as u32);
                constant(out, 3, 0);
                helper(out, "add_field", byte, word);
            }
            for value in args {
                out.isa(" mov w1, w9\n", " mov esi,eax\n");
                load(out, 2, value.id);
                constant(out, 3, value.ty.resource().is_some() as u32);
                helper(out, "add_field", byte, word);
            }
            store(out, 9, inst.outputs[0].id);
        }
        Op::VariantTag { tag, .. } => {
            load(out, 1, args[0].id);
            constant(out, 2, 0);
            constant(out, 3, 1);
            helper(out, "field", byte, word);
            constant(out, 2, tag as u32);
            out.isa(
                " cmp w9, w2\n csetm w9, eq\n",
                " cmp eax,edx\n sete al\n movzx eax,al\n neg eax\n",
            );
            store(out, 9, inst.outputs[1].id);
        }
        Op::Field { .. } | Op::VariantPayload { .. } => {
            let field = match inst.op {
                Op::Field { field, .. } => field,
                _ => Some(1),
            };
            let borrowed = matches!(args[0].ty, Type::Shared(_));
            for i in 0..inst.outputs.len() {
                load(out, 1, args[0].id);
                constant(out, 2, field.unwrap_or(i) as u32);
                constant(out, 3, borrowed as u32);
                helper(out, "field", byte, word);
                store(out, 9, frame.scratch + i);
            }
            if !borrowed {
                load(out, 1, args[0].id);
                helper(out, "drop", byte, word);
            }
            for (i, dest) in inst.outputs.iter().enumerate() {
                load(out, 9, frame.scratch + i);
                store(out, 9, dest.id);
            }
        }
        Op::SequenceLen | Op::NewSequence | Op::Sequence { .. } => {
            for (i, v) in args.iter().enumerate() {
                load(out, 1 + i as u8, v.id);
            }
            let name = match inst.op {
                Op::NewSequence => {
                    let Type::Sequence(s) = inst.outputs[0].ty else {
                        unreachable!()
                    };
                    constant(out, 2, s.weight as u32);
                    constant(out, 3, s.keyed as u32);
                    "sequence"
                }
                Op::SequenceLen => {
                    constant(out, 2, 0);
                    "size"
                }
                Op::Sequence { method, .. } => match method {
                    SequenceOp::Capacity => {
                        constant(out, 2, 1);
                        "size"
                    }
                    SequenceOp::Push => {
                        constant(out, 3, args[1].ty.resource().is_some() as u32);
                        "push_item"
                    }
                    SequenceOp::Pop => "pop_item",
                    SequenceOp::At => "at",
                    SequenceOp::KeyAt => "key_at",
                    SequenceOp::Put => {
                        constant(out, 4, args[2].ty.resource().is_some() as u32);
                        "put_item"
                    }
                    SequenceOp::Find => "map_find",
                    SequenceOp::Has | SequenceOp::Get | SequenceOp::Remove => {
                        constant(
                            out,
                            3,
                            match method {
                                SequenceOp::Has => 0,
                                SequenceOp::Get => 1,
                                _ => 2,
                            },
                        );
                        "map_read"
                    }
                },
                _ => unreachable!(),
            };
            helper(out, name, byte, word);
            if let Some(dest) = inst.outputs.last() {
                store(out, 9, dest.id);
            }
        }
        _ => return false,
    }
    true
}
