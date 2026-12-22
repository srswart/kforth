//! Single-threaded dispatch, like the Rust runtime with no worker permits.
//! A worker runs to completion at spawn. Its checked, linear handle keeps the
//! result in the parent's locals until join. A trap unwinds every active frame.
use super::{declare, global, records::Frame, storage::mem, storage::trap_if};
use crate::checker::Value;
use crate::runtime::tasks::{LIVE_LIMIT, START_LIMIT, STEP_LIMIT, TRANSFER_LIMIT};
use wasm_encoder::{
    CodeSection, Function, FunctionSection, GlobalSection, InstructionSink, TypeSection,
};

pub(super) struct Scheduler {
    steps: u32,
    starts: u32,
    slots: u32,
    transfers: Option<(u32, u32)>,
    pub charge: u32,
}

fn spend_one(out: &mut InstructionSink<'_>, remaining: u32) {
    out.global_get(remaining).i32_eqz();
    trap_if(out);
    out.global_get(remaining)
        .i32_const(1)
        .i32_sub()
        .global_set(remaining);
}

impl Scheduler {
    pub fn build(
        strings: bool,
        types: &mut TypeSection,
        funcs: &mut FunctionSection,
        code: &mut CodeSection,
        globals: &mut GlobalSection,
    ) -> Self {
        let steps = global(globals, 0);
        let charge = declare(types, funcs, 1, false);
        let mut body = Function::new([]);
        let out = &mut body.instructions();
        out.global_get(steps).local_get(0).i32_lt_u();
        trap_if(out);
        out.global_get(steps)
            .local_get(0)
            .i32_sub()
            .global_set(steps);
        out.end();
        code.function(&body);
        let transfers = strings.then(|| {
            let bytes = global(globals, 0);
            let charge = declare(types, funcs, 1, false);
            code.function(&super::byte_charge(bytes));
            (bytes, charge)
        });
        Self {
            steps,
            starts: global(globals, 0),
            slots: global(globals, 0),
            transfers,
            charge,
        }
    }

    // Only a public entry resets the shared budget, including after a trap.
    pub fn start(&self, out: &mut InstructionSink<'_>) {
        out.i32_const(STEP_LIMIT as i32).global_set(self.steps);
        out.i32_const(START_LIMIT as i32).global_set(self.starts);
        out.i32_const(LIVE_LIMIT as i32).global_set(self.slots);
        if let Some((bytes, _)) = self.transfers {
            out.i32_const(TRANSFER_LIMIT as i32).global_set(bytes);
        }
    }

    pub fn reserve(&self, out: &mut InstructionSink<'_>) {
        spend_one(out, self.starts);
        spend_one(out, self.slots);
    }

    pub fn transfer(&self, out: &mut InstructionSink<'_>, frame: &Frame<'_>, value: Value) {
        frame.visit_strings(value, |local| {
            let (_, charge) = self.transfers.expect("checked text transfer");
            out.local_get(local).i32_load(mem(0)).call(charge);
        });
    }

    // The checker rules out a second join, a dropped ticket or an escaping one.
    pub fn join(&self, out: &mut InstructionSink<'_>) {
        out.global_get(self.slots)
            .i32_const(1)
            .i32_add()
            .global_set(self.slots);
    }
}
