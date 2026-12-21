//! Per-instance transactions. See docs/tech-direction/storage.md for the layout.
use super::{Op, Word, bindings, channels, declare, global, records::Records, sequences, strings};
use crate::backend::{dependencies::Dependencies, storage_declarations, uses_buffers};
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
// Leave room for all remaining buffer work (up to 8 descriptor bytes per
// payload byte) and page rounding, even when text and buffers interleave.
pub(super) const ARENA_LIMIT: i32 = i32::MAX - PAGE - 9 * WORK as i32;

pub(super) fn mem(offset: u64) -> MemArg {
    // A temporary descriptor may follow an odd number of payload bytes.
    MemArg {
        offset,
        align: 0,
        memory_index: 0,
    }
}

pub(super) fn trap_if(out: &mut InstructionSink<'_>) {
    out.if_(BlockType::Empty).unreachable().end();
}

// Grow only when the high-water mark exceeds the pages already available.
fn grow(out: &mut InstructionSink<'_>, cursor: u32, pages: u32) {
    out.global_get(cursor).i32_const(PAGE - 1).i32_add();
    out.i32_const(16).i32_shr_u().local_tee(pages);
    out.memory_size(0).i32_gt_u().if_(BlockType::Empty);
    out.local_get(pages).memory_size(0).i32_sub().memory_grow(0);
    out.i32_const(-1).i32_eq();
    trap_if(out);
    out.end();
}

pub(super) struct Storage<'a> {
    pub channels: Option<channels::Pool>,
    pub bindings: bindings::Helpers,
    pub sequences: Option<sequences::Pool>,
    pub strings: Option<strings::Strings<'a>>,
    cells: i32,            // bytes before the first buffer slot
    table: i32,            // total bytes in one metadata table
    pub(super) arena: i32, // first temporary byte after banks and literals
    active: u32,
    cell_base: u32,
    pub(super) cursor: u32,
    pub(super) remaining: u32,
    pub(super) copy: u32,
    span: Option<u32>,
    reserve: Option<u32>,
    pub(super) allocate: u32,
    write: u32,
    commit: u32,
}

impl<'a> Storage<'a> {
    pub fn build(
        words: &[Word<'a>],
        records: &Records<'_>,
        types: &mut TypeSection,
        funcs: &mut FunctionSection,
        code: &mut CodeSection,
        globals: &mut GlobalSection,
        data: &mut DataSection,
    ) -> Result<Option<Self>, String> {
        let (values, lengths) = storage_declarations(words);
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
        let mut arena = second + bank;
        let literals = strings::literals(words, &mut arena, data)?;
        let deps = Dependencies::collect(words);
        let width = channels::width(words, records);
        if literals.is_none()
            && table == 0
            && !super::super::uses_sequences(words)
            && !uses_buffers(words)
            && deps.operations.is_empty()
            && width.is_none()
            && !deps.clone_image
        {
            return Ok(None);
        }
        if words.iter().any(super::super::component::owned) {
            // An aligned ABI result record, also scratch while lifting inputs.
            arena = arena.next_multiple_of(4) + 8;
            if arena + 16 * MAX_BUFFER as u64 > ARENA_LIMIT as u64 {
                return Err("wasm-direct: exchange exceeds address space".into());
            }
        }
        if arena > ARENA_LIMIT as u64 {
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

        let mut store = Self {
            channels: None,
            bindings: bindings::Helpers::default(),
            sequences: None,
            strings: None,
            cells: cells as i32,
            table: table as i32,
            arena: arena as i32,
            cell_base: global(globals, TABLE),
            active: global(globals, first as i32),
            cursor: global(globals, 0),
            remaining: global(globals, 0),
            copy: declare(types, funcs, 3, false),
            span: None,
            reserve: None,
            allocate: declare(types, funcs, 2, true),
            write: declare(types, funcs, 3, false),
            commit: declare(types, funcs, 0, false),
        };
        code.function(&copy_bytes());
        code.function(&store.allocator());
        code.function(&store.writer());
        code.function(&store.committer(first as i32, second as i32));
        if words
            .iter()
            .any(|word| word.instructions.iter().any(|inst| inst.op == Op::ByteSpan))
        {
            store.span = Some(declare(types, funcs, 3, true));
            code.function(&byte_span(store.remaining));
        }
        if super::super::uses_sequences(words) {
            store.sequences = Some(sequences::Pool::build(
                words, records, &mut store, types, funcs, code, globals,
            ));
        }
        store.strings = literals
            .map(|pool| strings::Strings::build(pool, &mut store, types, funcs, code, globals));
        store.bindings = bindings::Helpers::build(&deps, &mut store, types, funcs, code, globals)?;
        store.channels =
            width.map(|n| channels::Pool::build(n, &mut store, types, funcs, code, globals));
        Ok(Some(store))
    }

    pub fn pages(&self) -> u64 {
        (self.arena as u64).div_ceil(PAGE as u64)
    }

    pub fn start(&self, out: &mut InstructionSink<'_>, writes: bool) {
        out.i32_const(self.arena).global_set(self.cursor);
        self.bindings.start(out);
        if let Some(channels) = &self.channels {
            channels.start(out);
        }
        if let Some(sequences) = &self.sequences {
            sequences.start(out);
        }
        if let Some(strings) = &self.strings {
            strings.start(out);
        }
        out.i32_const(WORK as i32).global_set(self.remaining);
        if !writes {
            out.global_get(self.active).global_set(self.cell_base);
            return;
        }
        out.i32_const(TABLE).global_set(self.cell_base);
        out.i32_const(TABLE)
            .global_get(self.active)
            .i32_const(self.table)
            .call(self.copy);
    }

    pub fn finish(&self, out: &mut InstructionSink<'_>) {
        out.call(self.commit);
    }

    // Emit a single (size) -> previous cursor helper for the shared arena.
    // Callers charge their resource budget before requesting these bytes.
    pub(super) fn reserve(
        &mut self,
        types: &mut TypeSection,
        funcs: &mut FunctionSection,
        code: &mut CodeSection,
    ) -> u32 {
        if let Some(id) = self.reserve {
            return id;
        }
        let id = declare(types, funcs, 1, true);
        self.reserve = Some(id);
        const PAGES: u32 = 1;
        let mut f = Function::new([(1, ValType::I32)]);
        let out = &mut f.instructions();
        out.global_get(self.cursor)
            .i32_const(ARENA_LIMIT)
            .local_get(0)
            .i32_sub()
            .i32_gt_u();
        trap_if(out);
        out.global_get(self.cursor);
        out.global_get(self.cursor)
            .local_get(0)
            .i32_add()
            .global_set(self.cursor);
        grow(out, self.cursor, PAGES);
        out.end();
        code.function(&f);
        id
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
        grow(out, self.cursor, PAGES);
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
        self.detach(out, 0);
        out.local_get(0).i32_load(mem(4)).local_get(1).i32_add();
        out.local_get(2).i32_store8(mem(0)).end();
        f
    }

    fn detach(&self, out: &mut InstructionSink<'_>, handle: u32) {
        out.local_get(handle)
            .i32_load(mem(4))
            .i32_const(self.arena)
            .i32_lt_u();
        out.if_(BlockType::Empty);
        out.local_get(handle);
        out.local_get(handle).i32_load(mem(0));
        out.local_get(handle).i32_load(mem(4)).call(self.allocate);
        out.i32_load(mem(4)).i32_store(mem(4));
        out.end();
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
                out.global_get(self.cell_base)
                    .i32_const(i as i32 * 4)
                    .i32_add();
            }
            Op::BufferCell(i) => {
                out.i32_const(TABLE + self.cells + i as i32 * SLOT);
            }
            Op::Fetch | Op::BufferLen | Op::SequenceLen | Op::Len => {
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
            Op::Clone | Op::Utf8Bytes => {
                out.local_get(arg(0)).i32_load(mem(0));
                out.local_get(arg(0)).i32_load(mem(4)).call(self.allocate);
            }
            Op::ReadByte | Op::Utf8Byte => {
                bounds(out, arg(0), arg(1));
                out.local_get(arg(0))
                    .i32_load(mem(4))
                    .local_get(arg(1))
                    .i32_add()
                    .i32_load8_u(mem(0));
            }
            Op::ByteSpan => {
                out.local_get(arg(0))
                    .local_get(arg(1))
                    .local_get(arg(2))
                    .call(self.span.expect("checked bspan"));
            }
            Op::CopyBytes => {
                let (src, dst, from, to, count) = (arg(0), arg(1), arg(2), arg(3), arg(4));
                range(out, src, from, count);
                range(out, dst, to, count);
                out.local_get(count).if_(BlockType::Empty);
                out.local_get(count).global_get(self.remaining).i32_gt_u();
                trap_if(out);
                out.global_get(self.remaining)
                    .local_get(count)
                    .i32_sub()
                    .global_set(self.remaining);
                self.detach(out, dst);
                out.local_get(dst).i32_load(mem(4)).local_get(to).i32_add();
                out.local_get(src)
                    .i32_load(mem(4))
                    .local_get(from)
                    .i32_add();
                out.local_get(count).call(self.copy);
                out.end();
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

// Compare with the remaining length only after validating the offset.
// Unsigned comparisons also reject negative i32 arguments.
fn range(out: &mut InstructionSink<'_>, handle: u32, offset: u32, count: u32) {
    out.local_get(offset)
        .local_get(handle)
        .i32_load(mem(0))
        .i32_gt_u();
    trap_if(out);
    out.local_get(count)
        .local_get(handle)
        .i32_load(mem(0))
        .local_get(offset)
        .i32_sub()
        .i32_gt_u();
    trap_if(out);
}

fn bounds(out: &mut InstructionSink<'_>, handle: u32, index: u32) {
    out.local_get(index)
        .local_get(handle)
        .i32_load(mem(0))
        .i32_ge_u();
    trap_if(out);
}

fn byte_span(remaining: u32) -> Function {
    const DATA: u32 = 0;
    const CLASS: u32 = 1;
    const INDEX: u32 = 2;
    const LEN: u32 = 3;
    let mut f = Function::new([(1, ValType::I32)]);
    let out = &mut f.instructions();
    out.local_get(CLASS)
        .i32_load(mem(0))
        .i32_const(256)
        .i32_ne();
    trap_if(out);
    out.local_get(INDEX)
        .local_get(DATA)
        .i32_load(mem(0))
        .local_tee(LEN)
        .i32_gt_u();
    trap_if(out);
    out.local_get(DATA).i32_load(mem(4)).local_set(DATA);
    out.local_get(CLASS).i32_load(mem(4)).local_set(CLASS);
    out.block(BlockType::Empty).loop_(BlockType::Empty);
    out.local_get(INDEX).local_get(LEN).i32_eq().br_if(1);
    out.global_get(remaining).i32_eqz();
    trap_if(out);
    out.global_get(remaining)
        .i32_const(1)
        .i32_sub()
        .global_set(remaining);
    out.local_get(CLASS)
        .local_get(DATA)
        .local_get(INDEX)
        .i32_add()
        .i32_load8_u(mem(0));
    out.i32_add().i32_load8_u(mem(0)).i32_eqz().br_if(1);
    out.local_get(INDEX)
        .i32_const(1)
        .i32_add()
        .local_set(INDEX)
        .br(0);
    out.end().end().local_get(INDEX).end();
    f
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
