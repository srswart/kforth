//! Map slots own a key descriptor followed by the flattened value.
//! Searches return the address of the first match or the live end on a miss.
use super::*;
use crate::runtime::storage::{MAP_KEY_BYTES, MAP_PROBE_BYTES};
use wasm_encoder::{Function, ValType};

pub(super) fn find(charge: u32) -> Function {
    const POS: u32 = 0;
    const END: u32 = 1;
    const STRIDE: u32 = 2;
    const KEY: u32 = 3;
    const LEN: u32 = 4;
    const COST: u32 = 5;
    const CANDIDATE: u32 = 6;
    const I: u32 = 7;

    let mut f = Function::new([(4, ValType::I32)]);
    let out = &mut f.instructions();
    out.local_get(KEY)
        .i32_load(mem(0))
        .local_tee(LEN)
        .i32_const(MAP_KEY_BYTES as i32)
        .i32_gt_u();
    trap_if(out);
    let block = MAP_PROBE_BYTES as i32;
    out.local_get(LEN)
        .i32_const(block - 1)
        .i32_add()
        .i32_const(block)
        .i32_div_u()
        .i32_const(1)
        .i32_add()
        .local_set(COST);
    out.loop_(BlockType::Empty);
    out.local_get(POS)
        .local_get(END)
        .i32_eq()
        .if_(BlockType::Empty);
    out.local_get(END).return_().end();
    out.local_get(COST).call(charge);
    out.block(BlockType::Empty); // skip candidate on any mismatch
    out.local_get(POS)
        .i32_load(mem(0))
        .local_tee(CANDIDATE)
        .i32_load(mem(0))
        .local_get(LEN)
        .i32_ne()
        .br_if(0);
    out.i32_const(0).local_set(I);
    out.loop_(BlockType::Empty);
    out.local_get(I)
        .local_get(LEN)
        .i32_eq()
        .if_(BlockType::Empty);
    out.local_get(POS).return_().end();
    for handle in [CANDIDATE, KEY] {
        out.local_get(handle)
            .i32_load(mem(4))
            .local_get(I)
            .i32_add()
            .i32_load8_u(mem(0));
    }
    out.i32_ne().br_if(1);
    out.local_get(I).i32_const(1).i32_add().local_set(I).br(0);
    out.end().end();
    out.local_get(POS)
        .local_get(STRIDE)
        .i32_add()
        .local_set(POS)
        .br(0);
    out.end().unreachable().end();
    f
}

pub(super) struct Access<'a> {
    pub pool: &'a Pool,
    pub strings: &'a Strings<'a>,
    pub pos: u32,
    pub ty: SequenceType,
}

impl Access<'_> {
    pub fn lower(
        &self,
        out: &mut InstructionSink<'_>,
        inst: &Instruction<'_>,
        frame: &Frame<'_>,
        method: SequenceOp,
    ) {
        let h = inst.inputs[0].id as u32;
        let key = inst.inputs[1].id as u32;
        let pos = self.pos;
        let end = pos + 1;
        let scratch = pos + 2;
        let weight = i32::from(self.ty.weight);
        let stride = 4 * weight;

        if method == SequenceOp::KeyAt {
            out.local_get(key).local_get(h).i32_load(mem(0)).i32_ge_u();
            trap_if(out);
            out.i32_const(weight).call(self.pool.charge);
            slot(out, h, self.ty, Some(key));
            out.i32_load(mem(0)).local_set(scratch);
            self.strings.extend(out, None, scratch);
            out.local_set(inst.outputs[0].id as u32);
            return;
        }
        out.local_get(h).i32_const(8).i32_add();
        slot(out, h, self.ty, None);
        out.local_tee(end)
            .i32_const(stride)
            .local_get(key)
            .call(self.pool.find.unwrap())
            .local_set(pos);

        if method == SequenceOp::Put {
            out.local_get(pos)
                .local_get(end)
                .i32_eq()
                .if_(BlockType::Empty);
            out.local_get(h)
                .i32_load(mem(0))
                .local_get(h)
                .i32_load(mem(4))
                .i32_ge_u();
            trap_if(out);
            out.i32_const(weight).call(self.pool.charge);
            out.local_get(pos).local_get(key).i32_store(mem(0));
            change_len(out, h, 1);
            out.else_();
            out.i32_const(weight).call(self.pool.charge);
            // Keep the first key. Release the incoming key and old value.
            self.strings.release(out, key);
            for &offset in &self.pool.strings[self.ty.name()][1..] {
                out.local_get(pos).i32_load(mem(offset)).local_set(scratch);
                self.strings.release(out, scratch);
            }
            out.end();
            for (i, local) in frame.locals(inst.inputs[2]).enumerate() {
                out.local_get(pos)
                    .local_get(local)
                    .i32_store(mem(4 + 4 * i as u64));
            }
            return;
        }

        self.strings.release(out, key);
        if method == SequenceOp::Find {
            let mut result = frame.locals(inst.outputs[0]);
            let tag = result.next().unwrap();
            out.local_get(pos)
                .local_get(end)
                .i32_ne()
                .local_tee(tag)
                .if_(BlockType::Empty);
            out.i32_const(weight).call(self.pool.charge);
            for (i, dst) in result.enumerate() {
                out.local_get(pos)
                    .i32_load(mem(4 + i as u64 * 4))
                    .local_set(dst);
            }
            out.else_();
            for dst in frame.locals(inst.outputs[0]).skip(1) {
                out.i32_const(0).local_set(dst);
            }
            out.end();
            return;
        }
        if method == SequenceOp::Has {
            out.local_get(pos)
                .local_get(end)
                .i32_ne()
                .i32_const(-1)
                .i32_mul()
                .local_set(inst.outputs[0].id as u32);
            return;
        }
        out.local_get(pos).local_get(end).i32_eq();
        trap_if(out);
        if method == SequenceOp::Remove {
            // One unit per cell in the removed entry and shifted suffix.
            out.local_get(end)
                .local_get(pos)
                .i32_sub()
                .i32_const(4)
                .i32_div_u()
                .call(self.pool.charge);
            out.local_get(pos).i32_load(mem(0)).local_set(scratch);
            self.strings.release(out, scratch);
        } else {
            debug_assert_eq!(method, SequenceOp::Get);
            out.i32_const(weight).call(self.pool.charge);
        }
        for (i, local) in frame.locals(inst.outputs[0]).enumerate() {
            out.local_get(pos)
                .i32_load(mem(4 + 4 * i as u64))
                .local_set(local);
        }
        if method == SequenceOp::Remove {
            change_len(out, h, -1);
            // Overlapping left shift needs forward copies. The ordinary
            // disjoint byte-copy helper runs backwards.
            out.block(BlockType::Empty).loop_(BlockType::Empty);
            out.local_get(pos)
                .i32_const(stride)
                .i32_add()
                .local_tee(scratch)
                .local_get(end)
                .i32_eq()
                .br_if(1);
            out.local_get(pos)
                .local_get(scratch)
                .i32_load(mem(0))
                .i32_store(mem(0));
            out.local_get(pos)
                .i32_const(4)
                .i32_add()
                .local_set(pos)
                .br(0);
            out.end().end();
        }
    }
}
