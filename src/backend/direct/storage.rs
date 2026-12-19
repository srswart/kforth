//! Per-instance transactions. See docs/tech-direction/storage.md for the layout.
use super::{Op, Word, declare, global};
use crate::runtime::{
    output::OUTPUT_LIMIT,
    storage::{MAX_BUFFER, RETAINED, WORK},
};
use wasm_encoder::{
    BlockType, CodeSection, ConstExpr, DataSection, Function, FunctionSection, GlobalSection,
    InstructionSink, MemArg, TypeSection, ValType,
};

// Null means vacant. A zero-length owner can share an immutable (0, 0) descriptor.
const EMPTY: i32 = (OUTPUT_LIMIT + 1).next_multiple_of(4) as i32;
const TABLE: i32 = EMPTY + 8;
const SLOT: i32 = 12; // Handle, length, payload address.
const PAGE: i32 = 65536;

fn mem(offset: u64) -> MemArg {
    // A temporary descriptor may follow an odd number of payload bytes.
    MemArg {
        offset,
        align: 0,
        memory_index: 0,
    }
}

fn trap_if(out: &mut InstructionSink<'_>) {
    out.if_(BlockType::Empty).unreachable().end();
}

pub(super) struct Storage {
    cells: i32, // bytes before the first buffer slot
    table: i32, // total bytes in one metadata table
    arena: i32, // first byte after the two committed banks
    active: u32,
    cursor: u32,
    remaining: u32,
    copy: u32,
    allocate: u32,
    write: u32,
    commit: u32,
}

impl Storage {
    pub fn build(
        words: &[Word<'_>],
        types: &mut TypeSection,
        funcs: &mut FunctionSection,
        code: &mut CodeSection,
        globals: &mut GlobalSection,
        data: &mut DataSection,
    ) -> Result<Option<Self>, String> {
        let (values, lengths) = super::super::storage_declarations(words);
        let buffers = !lengths.is_empty()
            || words.iter().filter(|w| w.emitted()).any(|w| {
                w.inputs.iter().any(|v| v.ty == super::Type::Buffer)
                    || w.instructions.iter().any(|i| i.op == Op::Buffer)
            });
        if values.is_empty() && !buffers {
            return Ok(None);
        }
        // Prove all offsets (including page rounding) fit a positive Wasm i32.
        // Each nonempty temporary pays at least one byte for its 8-byte descriptor.
        let cells = values.len() as u64 * 4;
        let table = cells + lengths.len() as u64 * SLOT as u64;
        let bank = table
            + if lengths.is_empty() {
                0
            } else {
                RETAINED as u64
            };
        let first = TABLE as u64 + table;
        let second = first + bank;
        let arena = second + bank;
        if arena + 9 * WORK as u64 + PAGE as u64 > i32::MAX as u64 {
            return Err("wasm-direct: storage layout exceeds address space".into());
        }

        // Slots in the snapshot already refer to the descriptor addresses they
        // will occupy in the working table. Initial payloads are zero by default.
        let mut initial = values;
        let mut payload = (first + table) as i32;
        for len in lengths {
            let descriptor = TABLE + initial.len() as i32 * 4 + 4;
            initial.extend([descriptor, len, payload]);
            payload += len;
        }
        if !initial.is_empty() {
            data.active(
                0,
                &ConstExpr::i32_const(first as i32),
                initial
                    .into_iter()
                    .flat_map(i32::to_le_bytes)
                    .collect::<Vec<_>>(),
            );
        }

        let store = Self {
            cells: cells as i32,
            table: table as i32,
            arena: arena as i32,
            active: global(globals, first as i32),
            cursor: global(globals, 0),
            remaining: global(globals, 0),
            copy: declare(types, funcs, 3, false),
            allocate: declare(types, funcs, 2, true),
            write: declare(types, funcs, 3, false),
            commit: declare(types, funcs, 0, false),
        };
        code.function(&copy_bytes());
        code.function(&store.allocator());
        code.function(&store.writer());
        code.function(&store.committer(first as i32, second as i32));
        Ok(Some(store))
    }

    pub fn pages(&self) -> u64 {
        (self.arena as u64).div_ceil(PAGE as u64)
    }

    pub fn start(&self, out: &mut InstructionSink<'_>) {
        out.i32_const(self.arena).global_set(self.cursor);
        out.i32_const(WORK as i32).global_set(self.remaining);
        out.i32_const(TABLE)
            .global_get(self.active)
            .i32_const(self.table)
            .call(self.copy);
    }

    pub fn finish(&self, out: &mut InstructionSink<'_>) {
        out.call(self.commit);
    }

    // (length, source or zero) -> fresh handle. Never refund drops in this call.
    fn allocator(&self) -> Function {
        const HANDLE: u32 = 2;
        const PAGES: u32 = 3;
        let mut f = Function::new([(2, ValType::I32)]);
        let out = &mut f.instructions();
        out.local_get(0).i32_eqz().if_(BlockType::Empty);
        out.i32_const(EMPTY).return_().end();
        out.local_get(0).i32_const(MAX_BUFFER as i32).i32_gt_u();
        out.local_get(0)
            .global_get(self.remaining)
            .i32_gt_u()
            .i32_or();
        trap_if(out);
        out.global_get(self.remaining)
            .local_get(0)
            .i32_sub()
            .global_set(self.remaining);
        out.global_get(self.cursor).local_tee(HANDLE);
        out.local_get(0)
            .i32_add()
            .i32_const(8)
            .i32_add()
            .global_set(self.cursor);
        out.global_get(self.cursor).i32_const(PAGE - 1).i32_add();
        out.i32_const(16).i32_shr_u().local_tee(PAGES);
        out.memory_size(0).i32_gt_u().if_(BlockType::Empty);
        out.local_get(PAGES).memory_size(0).i32_sub().memory_grow(0);
        out.i32_const(-1).i32_eq();
        trap_if(out);
        out.end();
        out.local_get(HANDLE).local_get(0).i32_store(mem(0));
        out.local_get(HANDLE)
            .local_get(HANDLE)
            .i32_const(8)
            .i32_add()
            .i32_store(mem(4));
        out.local_get(HANDLE)
            .i32_load(mem(4))
            .local_get(1)
            .local_get(0)
            .call(self.copy);
        out.local_get(HANDLE).end();
        f
    }

    // (descriptor, index, byte). Detach once, even across a move to a new slot.
    fn writer(&self) -> Function {
        let mut f = Function::new([]);
        let out = &mut f.instructions();
        bounds(out, 0, 1);
        out.local_get(2).i32_const(255).i32_gt_u();
        trap_if(out);
        out.local_get(0)
            .i32_load(mem(4))
            .i32_const(self.arena)
            .i32_lt_u();
        out.if_(BlockType::Empty);
        out.local_get(0);
        out.local_get(0).i32_load(mem(0));
        out.local_get(0).i32_load(mem(4)).call(self.allocate);
        out.i32_load(mem(4)).i32_store(mem(4));
        out.end();
        out.local_get(0).i32_load(mem(4)).local_get(1).i32_add();
        out.local_get(2).i32_store8(mem(0)).end();
        f
    }

    // Repack live owners into the inactive bank. Neither moves nor replacement
    // preserve a descriptor's original slot, so rebuild the destination handles.
    fn committer(&self, first: i32, second: i32) -> Function {
        const BANK: u32 = 0;
        const SRC: u32 = 1;
        const DST: u32 = 2;
        const NEXT: u32 = 3;
        const OWNER: u32 = 4;
        const LEN: u32 = 5;
        let mut f = Function::new([(6, ValType::I32)]);
        let out = &mut f.instructions();
        out.global_get(self.active).i32_const(first).i32_eq();
        out.if_(BlockType::Result(ValType::I32))
            .i32_const(second)
            .else_()
            .i32_const(first)
            .end();
        out.local_tee(BANK)
            .i32_const(TABLE)
            .i32_const(self.cells)
            .call(self.copy);
        if self.cells < self.table {
            out.i32_const(TABLE + self.cells).local_set(SRC);
            out.local_get(BANK)
                .i32_const(self.cells)
                .i32_add()
                .local_set(DST);
            out.local_get(BANK)
                .i32_const(self.table)
                .i32_add()
                .local_set(NEXT);
            out.loop_(BlockType::Empty);
            out.local_get(SRC)
                .i32_load(mem(0))
                .local_tee(OWNER)
                .if_(BlockType::Empty);
            out.local_get(OWNER).i32_load(mem(0)).local_set(LEN);
            out.local_get(NEXT)
                .local_get(BANK)
                .i32_sub()
                .i32_const(self.table)
                .i32_sub();
            out.local_get(LEN)
                .i32_add()
                .i32_const(RETAINED as i32)
                .i32_gt_u();
            trap_if(out);
            out.local_get(DST)
                .local_get(SRC)
                .i32_const(4)
                .i32_add()
                .i32_store(mem(0));
            out.local_get(DST).local_get(LEN).i32_store(mem(4));
            out.local_get(DST).local_get(NEXT).i32_store(mem(8));
            out.local_get(NEXT)
                .local_get(OWNER)
                .i32_load(mem(4))
                .local_get(LEN)
                .call(self.copy);
            out.local_get(NEXT).local_get(LEN).i32_add().local_set(NEXT);
            out.else_();
            out.local_get(DST).i32_const(0).i32_store(mem(0));
            out.end();
            for addr in [SRC, DST] {
                out.local_get(addr)
                    .i32_const(SLOT)
                    .i32_add()
                    .local_set(addr);
            }
            out.local_get(SRC)
                .i32_const(TABLE + self.table)
                .i32_lt_u()
                .br_if(0);
            out.end();
        }
        // This is the only persistent state change. A trap cannot reach it.
        out.local_get(BANK).global_set(self.active).end();
        f
    }

    pub fn lower(
        &self,
        op: Op<'_>,
        arg: impl Fn(usize) -> u32,
        out: &mut InstructionSink<'_>,
    ) -> Result<(), String> {
        match op {
            Op::Cell(i) => {
                out.i32_const(TABLE + i as i32 * 4);
            }
            Op::BufferCell(i) => {
                out.i32_const(TABLE + self.cells + i as i32 * SLOT);
            }
            Op::Fetch | Op::BufferLen => {
                out.local_get(arg(0)).i32_load(mem(0));
            }
            Op::Store | Op::PutBuffer => {
                out.local_get(arg(1)).local_get(arg(0)).i32_store(mem(0));
            }
            Op::TakeBuffer => {
                out.local_get(arg(0)).i32_load(mem(0)).i32_eqz();
                trap_if(out);
                out.local_get(arg(0)).i32_load(mem(0));
                out.local_get(arg(0)).i32_const(0).i32_store(mem(0));
            }
            Op::Buffer => {
                out.local_get(arg(0)).i32_const(0).call(self.allocate);
            }
            Op::Clone => {
                out.local_get(arg(0)).i32_load(mem(0));
                out.local_get(arg(0)).i32_load(mem(4)).call(self.allocate);
            }
            Op::ReadByte => {
                bounds(out, arg(0), arg(1));
                out.local_get(arg(0))
                    .i32_load(mem(4))
                    .local_get(arg(1))
                    .i32_add()
                    .i32_load8_u(mem(0));
            }
            Op::WriteByte => {
                out.local_get(arg(0))
                    .local_get(arg(1))
                    .local_get(arg(2))
                    .call(self.write);
            }
            _ => return Err(format!("operation {op:?}")),
        }
        Ok(())
    }
}

fn bounds(out: &mut InstructionSink<'_>, handle: u32, index: u32) {
    out.local_get(index)
        .local_get(handle)
        .i32_load(mem(0))
        .i32_ge_u();
    trap_if(out);
}

// MVP has no memory.copy or memory.fill. Source zero means zero-fill.
// (destination, source, count) always denotes disjoint ranges.
fn copy_bytes() -> Function {
    let mut f = Function::new([]);
    let out = &mut f.instructions();
    out.local_get(2)
        .i32_eqz()
        .if_(BlockType::Empty)
        .return_()
        .end();
    out.loop_(BlockType::Empty);
    out.local_get(2).i32_const(1).i32_sub().local_set(2);
    out.local_get(0).local_get(2).i32_add();
    out.local_get(1).if_(BlockType::Result(ValType::I32));
    out.local_get(1).local_get(2).i32_add().i32_load8_u(mem(0));
    out.else_().i32_const(0).end();
    out.i32_store8(mem(0)).local_get(2).br_if(0);
    out.end().end();
    f
}
