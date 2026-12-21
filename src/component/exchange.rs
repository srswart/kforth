// Included in the generated wasm32 guest. All allocator metadata stays in Rust.
// A host pointer is an allocation lookup key. It is never dereferenced by us.
use super::{Buffer, MAX_BUFFER, SAVED, Store, WORK, tasks};
use std::cell::RefCell;
use std::rc::Rc;

type Boundary<T> = Result<T, &'static str>;

#[derive(Default)]
pub(super) struct Inputs(Vec<Vec<u8>>);

impl Inputs {
    fn take(&mut self, ptr: usize, len: usize) -> Boundary<Vec<u8>> {
        if len == 0 {
            return Ok(Vec::new());
        }
        let i = self
            .0
            .iter()
            .position(|v| v.as_ptr() as usize == ptr && v.len() == len)
            .ok_or("unknown input allocation or byte length")?;
        Ok(self.0.swap_remove(i))
    }

    pub(super) fn buffer(&mut self, state: &mut Store, ptr: usize, len: usize) -> Boundary<Buffer> {
        let bytes = self.take(ptr, len)?;
        state.charge(len)?;
        Ok(Buffer(Rc::new(bytes.to_vec())))
    }

    pub(super) fn string(&mut self, ptr: usize, len: usize) -> Boundary<String> {
        let bytes = self.take(ptr, len)?;
        tasks::text(len)?;
        Ok(std::str::from_utf8(&bytes)
            .map_err(|_| "invalid UTF-8")?
            .to_owned())
    }

    fn resize(&mut self, ptr: usize, old: usize, align: usize, new: usize) -> Boundary<usize> {
        if align != 1 || new > MAX_BUFFER {
            return Err("invalid canonical byte allocation");
        }
        let mut bytes = self.take(ptr, old)?;
        if new == 0 {
            return Ok(1);
        }
        if self.0.len() >= 16 || self.0.iter().map(Vec::len).sum::<usize>() + new > WORK {
            return Err("exchange allocation limit");
        }
        bytes.resize(new, 0);
        let ptr = bytes.as_ptr() as usize;
        self.0.push(bytes);
        Ok(ptr)
    }
}

struct Returned {
    word: usize,
    _payload: Vec<u8>,
    record: Box<[usize; 2]>,
}

thread_local! {
    static INPUTS: RefCell<Inputs> = RefCell::default();
    static RETURNED: RefCell<Option<Returned>> = const { RefCell::new(None) };
}

pub(super) fn ready() -> Boundary<()> {
    RETURNED.with_borrow(|slot| {
        if slot.is_none() {
            Ok(())
        } else {
            Err("post-return required")
        }
    })
}

pub(super) fn call<T>(body: impl FnOnce(&mut Store, &mut Inputs) -> Boundary<T>) -> T {
    // Take the whole argument frame. Failed conversions drop unclaimed inputs.
    let mut state = SAVED.with_borrow(Clone::clone);
    state.begin();
    let attempt = body(&mut state, &mut INPUTS.take());
    match attempt {
        Ok(result) => {
            SAVED.set(state);
            result
        }
        Err(reason) => {
            drop(state);
            checked(Err(reason))
        }
    }
}

pub(super) fn checked<T>(result: Boundary<T>) -> T {
    match result {
        Ok(value) => value,
        Err(_) => {
            INPUTS.take();
            std::arch::wasm32::unreachable()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn cabi_realloc(ptr: usize, old: usize, align: usize, new: usize) -> usize {
    checked(ready().and_then(|()| INPUTS.with_borrow_mut(|pool| pool.resize(ptr, old, align, new))))
}

pub(super) fn return_buffer(word: usize, state: &mut Store, value: Buffer) -> Boundary<usize> {
    state.charge(value.0.len())?;
    publish(word, &value.0)
}

pub(super) fn return_string(word: usize, value: String) -> Boundary<usize> {
    tasks::text(value.len())?;
    publish(word, value.as_bytes())
}

fn publish(word: usize, payload: &[u8]) -> Boundary<usize> {
    if payload.len() > MAX_BUFFER {
        return Err("export result exceeds 1 MiB");
    }
    let bytes = payload.to_vec();
    let record = Box::new([bytes.as_ptr() as usize, bytes.len()]);
    let address = record.as_ptr() as usize;
    RETURNED.set(Some(Returned {
        word,
        _payload: bytes,
        record,
    }));
    Ok(address)
}

pub(super) fn post(word: usize, address: usize) {
    let ok = RETURNED.with_borrow_mut(|slot| {
        if slot
            .as_ref()
            .is_some_and(|r| r.word == word && r.record.as_ptr() as usize == address)
        {
            slot.take();
            true
        } else {
            false
        }
    });
    if !ok {
        std::arch::wasm32::unreachable()
    }
}
