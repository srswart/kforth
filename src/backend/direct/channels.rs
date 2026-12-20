//! Both linear endpoints name the same pipe in the current call's arena.
//! A send owns its pending message until recv makes room in the single slot.
use super::{
    Op, Type, Value, Word, declare, global,
    records::{Frame, Records},
    storage::{Storage, mem, trap_if},
    tasks::Scheduler,
};
use crate::checker::Instruction;
use wasm_encoder::{
    BlockType, CodeSection, Function, FunctionSection, GlobalSection, InstructionSink, TypeSection,
};

// The first close marks the peer closed. The second recycles the pipe, using
// the same word as a link. Each message has a tag followed by flattened leaves.
const CLOSED: u64 = 0;
const SLOT: u64 = 4;
const EMPTY: i32 = 0;
const VALUE: i32 = 1;
const JOB: i32 = 2;

pub(super) struct Pool {
    free: u32,
    pending: u64,
    reserve: u32,
    copy: u32,
    release: Option<u32>,
}

pub(super) fn width(words: &[Word<'_>], records: &Records<'_>) -> Option<usize> {
    words
        .iter()
        .filter(|w| w.emitted())
        .flat_map(|w| &w.instructions)
        .filter(|i| i.op == Op::Channel)
        .map(|i| {
            records
                .leaves(&i.inputs[0].ty.message().unwrap().ty())
                .len()
        })
        .max()
}

impl Pool {
    pub fn build(
        width: usize,
        store: &mut Storage<'_>,
        types: &mut TypeSection,
        funcs: &mut FunctionSection,
        code: &mut CodeSection,
        globals: &mut GlobalSection,
    ) -> Self {
        // Every block fits the widest message used in this module. A new
        // channel can reuse any fully closed pipe, even for a different type.
        let pending = SLOT + 4 * (1 + width as u64);
        let release = store.strings.as_ref().map(|strings| {
            let id = declare(types, funcs, 1, false);
            let mut f = Function::new([]);
            let out = &mut f.instructions();
            strings.release(out, 0);
            out.end();
            code.function(&f);
            id
        });
        Self {
            free: global(globals, 0),
            pending,
            reserve: store.reserve(types, funcs, code),
            copy: store.copy,
            release,
        }
    }

    pub fn start(&self, out: &mut InstructionSink<'_>) {
        out.i32_const(0).global_set(self.free);
    }

    fn pair(&self, out: &mut InstructionSink<'_>, port: u32, sender: u32) {
        out.global_get(self.free).if_(BlockType::Empty);
        out.global_get(self.free)
            .local_tee(port)
            .i32_load(mem(CLOSED))
            .global_set(self.free);
        out.else_();
        out.i32_const((2 * self.pending - SLOT) as i32)
            .call(self.reserve)
            .local_set(port);
        out.end();
        out.local_get(port).local_set(sender);
        out.local_get(port).i32_const(0).i32_store(mem(CLOSED));
        out.local_get(port)
            .i32_const(EMPTY)
            .i32_store(mem(self.pending));
    }

    fn put(out: &mut InstructionSink<'_>, frame: &Frame<'_>, port: u32, at: u64, value: Value) {
        let tag = if matches!(value.ty, Type::Task(_)) {
            JOB
        } else {
            VALUE
        };
        out.local_get(port).i32_const(tag).i32_store(mem(at));
        for (i, local) in frame.locals(value).enumerate() {
            out.local_get(port)
                .local_get(local)
                .i32_store(mem(at + 4 * (i as u64 + 1)));
        }
    }

    fn collect(out: &mut InstructionSink<'_>, tasks: &Scheduler, port: u32, at: u64) {
        out.local_get(port)
            .i32_load(mem(at))
            .i32_const(JOB)
            .i32_eq()
            .if_(BlockType::Empty);
        tasks.join(out);
        out.end();
    }

    fn recv(
        &self,
        out: &mut InstructionSink<'_>,
        tasks: &Scheduler,
        frame: &Frame<'_>,
        port: u32,
        value: Value,
    ) {
        // An empty open pipe cannot progress on this thread. A drained pipe
        // with a closed sender fails at the same boundary.
        out.local_get(port).i32_load(mem(SLOT)).i32_eqz();
        trap_if(out);
        Self::collect(out, tasks, port, SLOT);
        for (i, local) in frame.locals(value).enumerate() {
            out.local_get(port)
                .i32_load(mem(SLOT + 4 * (i as u64 + 1)))
                .local_set(local);
        }
        // Move the tag with the bytes. A second recv may precede join.
        out.local_get(port)
            .i32_load(mem(self.pending))
            .if_(BlockType::Empty);
        out.local_get(port).i32_const(SLOT as i32).i32_add();
        out.local_get(port).i32_const(self.pending as i32).i32_add();
        out.i32_const((self.pending - SLOT) as i32).call(self.copy);
        out.local_get(port)
            .i32_const(EMPTY)
            .i32_store(mem(self.pending));
        out.else_();
        out.local_get(port).i32_const(EMPTY).i32_store(mem(SLOT));
        out.end();
    }

    fn close(
        &self,
        out: &mut InstructionSink<'_>,
        tasks: &Scheduler,
        frame: &Frame<'_>,
        endpoint: Value,
    ) {
        let port = endpoint.id as u32;
        if let Type::Receiver(message) = endpoint.ty {
            for at in [SLOT, self.pending] {
                out.local_get(port).i32_load(mem(at)).if_(BlockType::Empty);
                Self::collect(out, tasks, port, at);
                for (i, ty) in frame.records.leaves(&message.ty()).iter().enumerate() {
                    if *ty == Type::String {
                        out.local_get(port)
                            .i32_load(mem(at + 4 * (i as u64 + 1)))
                            .call(self.release.expect("owned message text"));
                    }
                }
                if at == self.pending {
                    // Cancel the blocked send's ticket. Leave a nonzero tag
                    // so joining this sender fails even after disposal.
                    tasks.join(out);
                }
                out.end();
            }
        }
        out.local_get(port)
            .i32_load(mem(CLOSED))
            .if_(BlockType::Empty);
        out.local_get(port)
            .global_get(self.free)
            .i32_store(mem(CLOSED));
        out.local_get(port).global_set(self.free);
        out.else_();
        out.local_get(port).i32_const(1).i32_store(mem(CLOSED));
        out.end();
    }

    pub fn lower(
        &self,
        out: &mut InstructionSink<'_>,
        tasks: &Scheduler,
        frame: &Frame<'_>,
        inst: &Instruction<'_>,
    ) {
        let first = inst.inputs[0];
        let port = first.id as u32;
        match inst.op {
            Op::Channel | Op::Send => {
                let value = *inst.inputs.last().unwrap();
                // A worker already paid for its result at spawn.
                if !matches!(value.ty, Type::Task(_)) {
                    tasks.transfer(out, frame, value);
                }
                let result = inst.outputs[0].id as u32;
                if inst.op == Op::Channel {
                    self.pair(out, result, inst.outputs[1].id as u32);
                    Self::put(out, frame, result, SLOT, value);
                } else {
                    out.local_get(port).i32_load(mem(CLOSED));
                    trap_if(out);
                    tasks.reserve(out);
                    out.local_get(port).local_set(result);
                    out.local_get(port)
                        .i32_load(mem(SLOT))
                        .if_(BlockType::Empty);
                    Self::put(out, frame, port, self.pending, value);
                    out.else_();
                    Self::put(out, frame, port, SLOT, value);
                    out.end();
                }
            }
            Op::Recv => self.recv(out, tasks, frame, port, inst.outputs[1]),
            Op::Close => self.close(out, tasks, frame, first),
            Op::Join => {
                // A completed send stays joinable after the receiver closes.
                out.local_get(port).i32_load(mem(self.pending));
                trap_if(out);
                tasks.join(out);
                frame.transfer(out, first, inst.outputs[0]);
            }
            _ => unreachable!("checked channel operation"),
        }
    }
}
