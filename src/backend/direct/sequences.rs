//! A handle points to (length, capacity) followed by fixed-stride slots.
//! The checker fixes the stride and element type. No references point inside.
mod maps;
use super::records::Frame;
use super::storage::{Storage, mem, trap_if};
use super::{Op, Type, Word, byte_charge, declare, global, strings::Strings};
use crate::checker::{Instruction, Origin, SequenceOp};
use crate::runtime::storage::{SEQUENCE_CAPACITY, SEQUENCE_WORK};
use crate::syntax::{Resource, SequenceType};
use std::collections::HashMap;
use wasm_encoder::{
    BlockType, CodeSection, FunctionSection, GlobalSection, InstructionSink, TypeSection,
};

pub(super) struct Pool {
    find: Option<u32>,
    remaining: u32,
    charge: u32,
    reserve: u32,
    // Offsets of owned strings in an element, including nested records.
    strings: HashMap<String, Vec<u64>>,
}

impl Pool {
    pub fn build(
        words: &[Word<'_>],
        records: &super::records::Records<'_>,
        store: &mut Storage<'_>,
        types: &mut TypeSection,
        funcs: &mut FunctionSection,
        code: &mut CodeSection,
        globals: &mut GlobalSection,
    ) -> Self {
        let remaining = global(globals, 0);
        let charge = declare(types, funcs, 1, false);
        code.function(&byte_charge(remaining));
        let reserve = store.reserve(types, funcs, code);
        let mut strings = HashMap::new();
        let mut find = None;
        for word in words {
            if let Origin::Sequence(item) = word.origin {
                let mut offsets = vec![];
                if word.output.unwrap().ty.is_map() {
                    offsets.push(0);
                    find.get_or_insert_with(|| {
                        let id = declare(types, funcs, 4, true);
                        code.function(&maps::find(charge));
                        id
                    });
                }
                let base = offsets.len();
                for (i, ty) in records.leaves(&item).iter().enumerate() {
                    if *ty == Type::String {
                        offsets.push(4 * (base + i) as u64);
                    }
                }
                strings.insert(word.path.clone(), offsets);
            }
        }
        Self {
            find,
            remaining,
            charge,
            reserve,
            strings,
        }
    }

    pub fn temps(&self) -> u32 {
        if self.find.is_some() { 3 } else { 1 }
    }

    pub fn start(&self, out: &mut InstructionSink<'_>) {
        out.i32_const(SEQUENCE_WORK as i32)
            .global_set(self.remaining);
    }

    pub fn lower(
        &self,
        out: &mut InstructionSink<'_>,
        inst: &Instruction<'_>,
        frame: &Frame<'_>,
        tmp: u32,
        strings: Option<&Strings<'_>>,
    ) {
        let arg = |i: usize| inst.inputs[i].id as u32;
        let h = arg(0);
        if inst.op == Op::NewSequence {
            let Type::Sequence(ty) = inst.outputs[0].ty else {
                unreachable!()
            };
            out.local_get(h)
                .i32_const(SEQUENCE_CAPACITY as i32)
                .i32_gt_u();
            trap_if(out);
            out.local_get(h)
                .i32_const(ty.weight as i32)
                .i32_mul()
                .local_tee(tmp)
                .i32_const(1)
                .i32_add()
                .call(self.charge);
            out.local_get(tmp)
                .i32_const(4)
                .i32_mul()
                .i32_const(8)
                .i32_add()
                .call(self.reserve)
                .local_tee(tmp)
                .i32_const(0)
                .i32_store(mem(0));
            out.local_get(tmp).local_get(h).i32_store(mem(4));
            out.local_get(tmp).local_set(inst.outputs[0].id as u32);
            return;
        }
        let Op::Sequence { method, .. } = inst.op else {
            unreachable!()
        };
        let (Type::Shared(Resource::Sequence(ty)) | Type::Exclusive(Resource::Sequence(ty))) =
            inst.inputs[0].ty
        else {
            unreachable!()
        };
        if method == SequenceOp::Capacity {
            out.local_get(h)
                .i32_load(mem(4))
                .local_set(inst.outputs[0].id as u32);
            return;
        }
        if ty.keyed {
            maps::Access {
                pool: self,
                strings: strings.expect("map key"),
                pos: tmp,
                ty,
            }
            .lower(out, inst, frame, method);
            return;
        }
        match method {
            SequenceOp::Push => {
                out.local_get(h)
                    .i32_load(mem(0))
                    .local_get(h)
                    .i32_load(mem(4))
                    .i32_ge_u();
            }
            SequenceOp::Pop => {
                out.local_get(h).i32_load(mem(0)).i32_eqz();
            }
            SequenceOp::At => {
                out.local_get(arg(1))
                    .local_get(h)
                    .i32_load(mem(0))
                    .i32_ge_u();
            }
            _ => unreachable!("not an indexed sequence operation"),
        }
        trap_if(out);
        out.i32_const(ty.weight as i32).call(self.charge);
        if method == SequenceOp::Pop {
            change_len(out, h, -1);
        }
        slot(out, h, ty, (method == SequenceOp::At).then(|| arg(1)));
        out.local_set(tmp);
        if method == SequenceOp::Push {
            for (i, local) in frame.locals(inst.inputs[1]).enumerate() {
                out.local_get(tmp)
                    .local_get(local)
                    .i32_store(mem(4 * i as u64));
            }
            change_len(out, h, 1);
        } else {
            for (i, local) in frame.locals(inst.outputs[0]).enumerate() {
                out.local_get(tmp)
                    .i32_load(mem(4 * i as u64))
                    .local_set(local);
            }
        }
    }

    // A popped slot can still hold stale bits. Visit only the live prefix.
    pub fn release(
        &self,
        out: &mut InstructionSink<'_>,
        h: u32,
        ty: SequenceType,
        strings: Option<&Strings<'_>>,
        tmp: u32,
    ) {
        let offsets = &self.strings[ty.name()];
        let Some(strings) = strings.filter(|_| !offsets.is_empty()) else {
            return;
        };
        out.block(BlockType::Empty).loop_(BlockType::Empty);
        out.local_get(h).i32_load(mem(0)).i32_eqz().br_if(1);
        change_len(out, h, -1);
        for &offset in offsets {
            slot(out, h, ty, None);
            out.i32_load(mem(offset)).local_set(tmp);
            strings.release(out, tmp);
        }
        out.br(0).end().end();
    }
}

fn change_len(out: &mut InstructionSink<'_>, handle: u32, delta: i32) {
    out.local_get(handle)
        .local_get(handle)
        .i32_load(mem(0))
        .i32_const(delta)
        .i32_add()
        .i32_store(mem(0));
}

fn slot(out: &mut InstructionSink<'_>, handle: u32, ty: SequenceType, index: Option<u32>) {
    out.local_get(handle).i32_const(8).i32_add();
    if let Some(i) = index {
        out.local_get(i);
    } else {
        out.local_get(handle).i32_load(mem(0));
    }
    out.i32_const(4 * i32::from(ty.weight)).i32_mul().i32_add();
}
