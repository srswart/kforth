//! Private ABI for checked ARM64 programs. Only the generated shim supplies pointers.
//! A resource helper returns the low 32 result bits, or -1 with a recorded reason.
#![cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
#[path = "../../../src/runtime/channel.rs"]
mod channel;
#[allow(dead_code)]
#[path = "../../../src/runtime/storage.rs"]
mod storage;
#[allow(dead_code)]
#[path = "../../../src/runtime/tasks.rs"]
mod tasks;
use std::{
    ffi::{CString, c_char},
    slice,
};
use storage::{Buffer, Store};

#[path = "../../../src/bindings/crc32.rs"]
mod crc32;

enum Owner {
    Job(tasks::Job<'static, workers::Delivery>),
    Port(channel::Port<'static, workers::Delivery>),
    Record(Vec<Item>),
    Sequence(storage::Sequence<Item>),
    Map(storage::Sequence<(String, Item)>),
    Image(kforth_image::Image),
    Buffer(Buffer),
    Text(String),
}

// Only values represented by handles occupy the owner table. A field moves its
// underlying owner into the aggregate, so dropping any subtree runs normal Rust Drop.
enum Item {
    Scalar(u32),
    Owned(Box<Owner>),
}

impl Item {
    fn copy_value(&self) -> Self {
        match self {
            Self::Scalar(n) => Self::Scalar(*n),
            Self::Owned(owner) => Self::Owned(Box::new(owner.copy_record())),
        }
    }
}
impl Owner {
    fn copy_record(&self) -> Self {
        let Self::Record(fields) = self else {
            unreachable!("checked copyable record")
        };
        Self::Record(fields.iter().map(Item::copy_value).collect())
    }
}
#[derive(Default)]
struct Owners {
    slots: Vec<Option<Owner>>,
    free: Vec<usize>,
    #[cfg(test)]
    released: std::rc::Rc<std::cell::Cell<usize>>,
}

impl Owners {
    fn item(&mut self, id: u32, owned: u32) -> Item {
        if owned == 0 {
            Item::Scalar(id)
        } else {
            Item::Owned(Box::new(self.take(id)))
        }
    }
    fn publish(&mut self, value: Item) -> u32 {
        match value {
            Item::Scalar(n) => n,
            Item::Owned(owner) => self.insert(*owner),
        }
    }
    fn get(&self, id: u32) -> &Owner {
        self.slots[id as usize].as_ref().expect("live owner")
    }
    fn get_mut(&mut self, id: u32) -> &mut Owner {
        self.slots[id as usize].as_mut().expect("live owner")
    }
    fn insert(&mut self, value: Owner) -> u32 {
        if let Some(id) = self.free.pop() {
            self.slots[id] = Some(value);
            id as u32
        } else {
            self.slots.push(Some(value));
            (self.slots.len() - 1) as u32
        }
    }

    fn take(&mut self, id: u32) -> Owner {
        let value = self.slots[id as usize].take().expect("checked live owner");
        self.free.push(id as usize);
        value
    }

    fn release(&mut self, id: u32) {
        drop(self.take(id));
        #[cfg(test)]
        self.released.set(self.released.get() + 1);
    }

    fn clear(&mut self) {
        for id in 0..self.slots.len() {
            if self.slots[id].is_some() {
                self.release(id as u32);
            }
        }
    }

    fn buffer(&self, id: u32) -> &Buffer {
        let Some(Owner::Buffer(b)) = &self.slots[id as usize] else {
            unreachable!("checked buffer")
        };
        b
    }
    fn buffer_mut(&mut self, id: u32) -> &mut Buffer {
        let Some(Owner::Buffer(b)) = &mut self.slots[id as usize] else {
            unreachable!("checked buffer")
        };
        b
    }
    fn text(&self, id: u32) -> &String {
        let Some(Owner::Text(s)) = &self.slots[id as usize] else {
            unreachable!("checked string")
        };
        s
    }
}

#[repr(C)]
struct Literal {
    bytes: *const u8,
    len: usize,
}

// The emitter places both the descriptor table and its bytes in immutable static sections.
unsafe impl Sync for Literal {}

struct State {
    store: Store,
    saved: Option<Store>,
    owners: Owners,
    literals: &'static [Literal],
    error: CString,
    meter_text: bool,
    last_reason: &'static str,
    last_location: Option<workers::Location>,
}

type ResultOf<T> = Result<T, &'static str>;

impl State {
    fn literal(&self, id: u32) -> &'static str {
        let lit = &self.literals[id as usize];
        // The emitter writes UTF-8 bytes and their length in immutable Mach-O sections.
        unsafe { std::str::from_utf8_unchecked(slice::from_raw_parts(lit.bytes, lit.len)) }
    }
    fn charge_text(&mut self, n: usize) -> ResultOf<()> {
        if self.meter_text {
            tasks::text(n)?;
        }
        Ok(())
    }
    fn outcome(&mut self, r: ResultOf<u32>) -> i64 {
        match r {
            Ok(n) => i64::from(n),
            Err(e) => {
                self.last_reason = e;
                self.error = CString::new(e).unwrap();
                -1
            }
        }
    }
}

// Arrays point into the generated program and outlive every context.
#[unsafe(no_mangle)]
unsafe extern "C" fn kf_state_new_v1(
    cells: *const i32,
    n: usize,
    lengths: *const i32,
    m: usize,
    literals: *const Literal,
    k: usize,
) -> *mut State {
    let mut store = Store::default();
    unsafe {
        store.cells = slice::from_raw_parts(cells, n).to_vec();
        store
            .initialize(slice::from_raw_parts(lengths, m).iter().copied())
            .expect("checked buffer declarations");
    }
    Box::into_raw(Box::new(State {
        store,
        saved: None,
        owners: Owners::default(),
        literals: unsafe { slice::from_raw_parts(literals, k) },
        error: CString::default(),
        meter_text: false,
        last_reason: "",
        last_location: None,
    }))
}

#[unsafe(no_mangle)]
unsafe extern "C" fn kf_state_delete_v1(s: *mut State) {
    drop(unsafe { Box::from_raw(s) });
}

#[unsafe(no_mangle)]
extern "C" fn kf_try_steps_v2(count: u32) -> u32 {
    u32::from(tasks::spend(count.into()).is_ok())
}

#[unsafe(no_mangle)]
extern "C" fn kf_command_begin_v2(finite: bool, steps: u64) {
    tasks::begin_command(finite.then_some(steps));
}

#[unsafe(no_mangle)]
extern "C" fn kf_begin_v1(s: &mut State, snapshot: bool, task_submission: bool) {
    s.last_location = None;
    s.store.begin();
    s.saved = snapshot.then(|| s.store.clone());
    s.meter_text = task_submission;
    if task_submission {
        tasks::begin();
    }
}

#[unsafe(no_mangle)]
extern "C" fn kf_end_v1(s: &mut State, success: bool) -> i64 {
    // Only a committing command/export retains storage. A probe discards its whole state.
    let retained = if success && s.saved.is_some() {
        s.store.check_retained(std::iter::empty())
    } else {
        Ok(())
    };
    if let Some(saved) = s.saved.take()
        && (!success || retained.is_err())
    {
        s.store = saved;
    }
    s.owners.clear();
    s.outcome(retained.map(|_| 0))
}
#[unsafe(no_mangle)]
extern "C" fn kf_reason_v1(s: &State) -> *const c_char {
    s.error.as_ptr()
}

// The test host owns these byte slices. Only the checked handle crosses a word frame.
#[unsafe(no_mangle)]
unsafe extern "C" fn kf_import_v1(s: &mut State, data: *const u8, len: usize) -> i64 {
    if len > storage::MAX_BUFFER {
        return s.outcome(Err("input exceeds 1 MiB"));
    }
    let bytes = unsafe { slice::from_raw_parts(data, len) };
    let result = s
        .store
        .import_bytes(bytes)
        .map(|b| s.owners.insert(Owner::Buffer(b)));
    s.outcome(result)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn kf_export_v1(s: &mut State, id: u32, dst: *mut u8, capacity: usize) -> i64 {
    let Owner::Buffer(buffer) = s.owners.take(id) else {
        unreachable!("checked Buffer result")
    };
    let result = s.store.bytes_for_copy(&buffer).and_then(|bytes| {
        if bytes.len() > capacity {
            return Err("export result exceeds host buffer");
        }
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, bytes.len());
        }
        Ok(bytes.len() as u32)
    });
    s.outcome(result)
}

// Symbols encode the checked operation. Generated calls pass integer bits and handle IDs.
macro_rules! helper {
    ($name:ident, $op:ident $(, $arg:ident)*) => {
        #[unsafe(no_mangle)]
        extern "C" fn $name(state: &mut State, $($arg: u32),*) -> i64 {
            let result = state.$op($($arg),*);
            state.outcome(result)
        }
    };
}

impl State {
    fn poll_cancelled(&mut self) -> ResultOf<u32> {
        tasks::poll_cancelled()?;
        Ok(0)
    }
    fn tick(&mut self) -> ResultOf<u32> {
        tasks::tick()?;
        Ok(0)
    }
    fn literal_id(&mut self, id: u32) -> ResultOf<u32> {
        self.charge_text(self.literal(id).len())?;
        Ok(id)
    }
    fn string(&mut self, id: u32) -> ResultOf<u32> {
        let text = self.literal(id);
        self.charge_text(text.len())?;
        Ok(self.owners.insert(Owner::Text(text.to_owned())))
    }
    fn append(&mut self, id: u32, txt: u32) -> ResultOf<u32> {
        let extra = self.literal(txt);
        self.charge_text(extra.len())?;
        let Some(Owner::Text(text)) = &mut self.owners.slots[id as usize] else {
            unreachable!("checked string")
        };
        text.push_str(extra);
        Ok(id)
    }
    fn text_len(&mut self, id: u32) -> ResultOf<u32> {
        Ok(
            i32::try_from(self.owners.text(id).len()).map_err(|_| "string length exceeds i32")?
                as u32,
        )
    }
    fn utf8_bytes(&mut self, id: u32) -> ResultOf<u32> {
        let b = self.store.copy_utf8(self.owners.text(id))?;
        Ok(self.owners.insert(Owner::Buffer(b)))
    }
    fn utf8_byte(&mut self, id: u32, index: u32) -> ResultOf<u32> {
        Ok(u32::from(
            *self
                .owners
                .text(id)
                .as_bytes()
                .get(index as usize)
                .ok_or("UTF-8 byte index out of bounds")?,
        ))
    }
    fn prefix(&mut self, id: u32, len: u32) -> ResultOf<u32> {
        let part = self
            .owners
            .text(id)
            .get(..len as usize)
            .ok_or("invalid UTF-8 prefix length")?;
        let size = part.len();
        self.charge_text(size)?;
        let copy = self.owners.text(id)[..size].to_owned();
        Ok(self.owners.insert(Owner::Text(copy)))
    }
    fn buffer(&mut self, len: u32) -> ResultOf<u32> {
        let b = self.store.allocate(len as i32)?;
        Ok(self.owners.insert(Owner::Buffer(b)))
    }
    fn buffer_len(&mut self, id: u32) -> ResultOf<u32> {
        Ok(self.owners.buffer(id).len() as u32)
    }
    fn read(&mut self, id: u32, index: u32) -> ResultOf<u32> {
        Ok(self.owners.buffer(id).read(index as i32)? as u32)
    }
    fn write(&mut self, id: u32, index: u32, byte: u32) -> ResultOf<u32> {
        self.store
            .write(self.owners.buffer_mut(id), index as i32, byte as i32)?;
        Ok(0)
    }
    fn span(&mut self, data: u32, class: u32, start: u32) -> ResultOf<u32> {
        Ok(self.store.byte_span(
            self.owners.buffer(data),
            self.owners.buffer(class),
            start as i32,
        )? as u32)
    }
    fn copy(&mut self, src: u32, dst: u32, from: u32, to: u32, count: u32) -> ResultOf<u32> {
        let [src, dst] = self
            .owners
            .slots
            .get_disjoint_mut([src as usize, dst as usize])
            .expect("checked disjoint loans");
        let (Some(Owner::Buffer(a)), Some(Owner::Buffer(b))) = (src, dst) else {
            unreachable!("checked buffers")
        };
        self.store
            .copy_range(a, b, from as i32, to as i32, count as i32)?;
        Ok(0)
    }
    fn clone_buffer(&mut self, id: u32) -> ResultOf<u32> {
        let b = self.store.copy_buffer(self.owners.buffer(id))?;
        Ok(self.owners.insert(Owner::Buffer(b)))
    }
    fn clone_text(&mut self, id: u32) -> ResultOf<u32> {
        self.charge_text(self.owners.text(id).len())?;
        let txt = self.owners.text(id).clone();
        Ok(self.owners.insert(Owner::Text(txt)))
    }
    fn drop_owner(&mut self, id: u32) -> ResultOf<u32> {
        self.owners.release(id);
        Ok(0)
    }
    fn fetch(&mut self, slot: u32) -> ResultOf<u32> {
        Ok(self.store.cells[slot as usize] as u32)
    }
    fn store(&mut self, value: u32, slot: u32) -> ResultOf<u32> {
        self.store.cells[slot as usize] = value as i32;
        Ok(0)
    }
    fn take_buffer(&mut self, slot: u32) -> ResultOf<u32> {
        let b = self.store.take(slot as usize)?;
        Ok(self.owners.insert(Owner::Buffer(b)))
    }
    fn put_buffer(&mut self, id: u32, slot: u32) -> ResultOf<u32> {
        let Owner::Buffer(b) = self.owners.take(id) else {
            unreachable!("checked buffer")
        };
        self.store.put(slot as usize, b);
        Ok(0)
    }
}
mod aggregates;
mod bindings;
mod workers;

helper!(kf_tick_v1, tick);
helper!(kf_poll_cancelled_v1, poll_cancelled);
helper!(kf_literal_v1, literal_id, id);
helper!(kf_string_v1, string, id);
helper!(kf_append_v1, append, id, txt);
helper!(kf_text_len_v1, text_len, id);
helper!(kf_utf8_bytes_v1, utf8_bytes, id);
helper!(kf_utf8_byte_v1, utf8_byte, id, index);
helper!(kf_prefix_v1, prefix, id, len);
helper!(kf_buffer_v1, buffer, len);
helper!(kf_buffer_len_v1, buffer_len, id);
helper!(kf_read_v1, read, id, index);
helper!(kf_write_v1, write, id, index, byte);
helper!(kf_span_v1, span, data, class, start);
helper!(kf_copy_v1, copy, src, dst, from, to, count);
helper!(kf_clone_buffer_v1, clone_buffer, id);
helper!(kf_clone_text_v1, clone_text, id);
helper!(kf_drop_v1, drop_owner, id);
helper!(kf_fetch_v1, fetch, slot);
helper!(kf_store_v1, store, value, slot);
helper!(kf_take_v1, take_buffer, slot);
helper!(kf_put_v1, put_buffer, id, slot);

// Every new command and probe requires this link-time compatibility marker.
#[unsafe(no_mangle)]
pub extern "C" fn kf_arm64_runtime_abi_v2() {}

#[cfg(target_os = "linux")]
#[unsafe(no_mangle)]
pub extern "C" fn kf_linux_runtime_abi_v2() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> State {
        let mut store = Store::default();
        store.cells.push(7);
        store.initialize([0].into_iter()).unwrap();
        State {
            store,
            saved: None,
            owners: Owners::default(),
            literals: &[],
            error: CString::default(),
            meter_text: false,
            last_reason: "",
            last_location: None,
        }
    }

    #[test]
    fn moved_owner_released_once_on_explicit_drop_and_on_unwind() {
        for success in [true, false] {
            let mut state = context();
            kf_begin_v1(&mut state, true, false);
            let id = kf_buffer_v1(&mut state, 1) as u32;
            assert_eq!(kf_put_v1(&mut state, id, 0), 0);
            let moved = kf_take_v1(&mut state, 0) as u32;
            assert_eq!(state.owners.released.get(), 0);
            if success {
                assert_eq!(kf_drop_v1(&mut state, moved), 0);
            } else {
                assert_eq!(kf_read_v1(&mut state, moved, 1), -1);
            }
            assert_eq!(kf_end_v1(&mut state, success), 0);
            assert_eq!(state.owners.released.get(), 1);
            assert_eq!(state.store.buffers[0].is_some(), !success);
        }
    }

    #[test]
    fn retained_failure_rolls_back_cells_and_buffer_slots() {
        let mut state = context();
        state.store.initialize([0, 0, 0].into_iter()).unwrap();
        kf_begin_v1(&mut state, true, false);
        kf_store_v1(&mut state, 99, 0);
        for (slot, len) in [1048576, 1048576, 1].into_iter().enumerate() {
            let id = kf_buffer_v1(&mut state, len) as u32;
            kf_put_v1(&mut state, id, slot as u32);
        }
        assert_eq!(kf_end_v1(&mut state, true), -1);
        assert_eq!(state.store.cells, [7]);
        assert!(
            state
                .store
                .buffers
                .iter()
                .all(|b| b.as_ref().unwrap().len() == 0)
        );
    }
}
