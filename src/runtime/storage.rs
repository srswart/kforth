// Shared by the interpreter and generated Rust. Locations are typed by the
// checker. A slot index is internal and never a host address.
use std::rc::Rc;

pub const MAX_BUFFER: usize = 1024 * 1024;
pub const RETAINED: usize = 2 * MAX_BUFFER;
pub(crate) const WORK: usize = 4 * MAX_BUFFER;

pub fn byte_length(length: i32) -> Result<usize, &'static str> {
    if !(0..=MAX_BUFFER as i32).contains(&length) {
        return Err("buffer length must be in 0..1048576");
    }
    Ok(length as usize)
}

// Rust snapshots may share the allocation. The language's explicit CLONE
// always goes through Store::copy_buffer and pays for a new allocation.
#[derive(Clone, Debug, PartialEq)]
pub struct Buffer(Rc<Vec<u8>>);

impl Buffer {
    pub fn len(&self) -> i32 {
        self.0.len() as i32
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn preview(&self) -> Vec<u8> {
        self.0.iter().take(16).copied().collect()
    }

    fn index(&self, index: i32) -> Result<usize, &'static str> {
        if !(0..self.len()).contains(&index) {
            return Err("buffer index out of bounds");
        }
        Ok(index as usize)
    }

    fn range(&self, start: i32, count: i32) -> Result<std::ops::Range<usize>, &'static str> {
        if !(0..=self.len()).contains(&start) || !(0..=self.len() - start).contains(&count) {
            return Err("buffer range out of bounds");
        }
        Ok(start as usize..(start + count) as usize)
    }

    pub fn read(&self, index: i32) -> Result<i32, &'static str> {
        Ok(i32::from(self.0[self.index(index)?]))
    }
}

#[derive(Clone, Default)]
pub struct Store {
    pub cells: Vec<i32>,
    pub buffers: Vec<Option<Buffer>>,
    work: usize,
    sequence_work: usize,
}

impl Store {
    pub fn begin(&mut self) {
        self.work = 0;
        self.sequence_work = 0;
    }

    fn charge(&mut self, bytes: usize) -> Result<(), &'static str> {
        if bytes > WORK - self.work {
            return Err("buffer work exceeds 4 MiB");
        }
        self.work += bytes;
        Ok(())
    }

    pub fn byte_span(
        &mut self,
        data: &Buffer,
        class: &Buffer,
        start: i32,
    ) -> Result<i32, &'static str> {
        if class.len() != 256 {
            return Err("bspan requires a 256-byte class table");
        }
        let mut index = data.range(start, 0)?.start;
        while index < data.0.len() {
            self.charge(1)?;
            let byte = data.0[index];
            if class.0[usize::from(byte)] == 0 {
                break;
            }
            index += 1;
        }
        Ok(index as i32)
    }

    /// Charge the owned byte exchange independently of work in the checked body.
    pub fn import_bytes(&mut self, bytes: &[u8]) -> Result<Buffer, &'static str> {
        if bytes.len() > MAX_BUFFER {
            return Err("input exceeds 1 MiB");
        }
        self.charge(bytes.len())?;
        Ok(Buffer(Rc::new(bytes.to_vec())))
    }

    pub fn bytes_for_copy<'a>(&mut self, value: &'a Buffer) -> Result<&'a [u8], &'static str> {
        self.charge(value.0.len())?;
        Ok(&value.0)
    }

    pub fn copy_utf8(&mut self, text: &str) -> Result<Buffer, &'static str> {
        if text.len() > MAX_BUFFER {
            return Err("UTF-8 bytes exceed buffer limit");
        }
        self.import_bytes(text.as_bytes())
    }

    pub fn allocate(&mut self, length: i32) -> Result<Buffer, &'static str> {
        let bytes = byte_length(length)?;
        self.charge(bytes)?;
        Ok(Buffer(Rc::new(vec![0; bytes])))
    }

    pub fn initialize(&mut self, lengths: impl Iterator<Item = i32>) -> Result<(), &'static str> {
        for length in lengths.skip(self.buffers.len()) {
            let buffer = self.allocate(length)?;
            self.buffers.push(Some(buffer));
        }
        Ok(())
    }

    pub fn take(&mut self, slot: usize) -> Result<Buffer, &'static str> {
        self.buffers[slot].take().ok_or("buffer slot is empty")
    }

    pub fn put(&mut self, slot: usize, value: Buffer) {
        self.buffers[slot] = Some(value);
    }

    pub fn check_retained<'a>(
        &'a self,
        stack: impl Iterator<Item = &'a Buffer>,
    ) -> Result<(), &'static str> {
        self.buffers
            .iter()
            .flatten()
            .chain(stack)
            .try_fold(RETAINED, |left, b| {
                left.checked_sub(b.0.len())
                    .ok_or("retained buffers exceed 2 MiB")
            })?;
        Ok(())
    }

    pub fn copy_buffer(&mut self, buffer: &Buffer) -> Result<Buffer, &'static str> {
        Ok(Buffer(Rc::new(self.bytes_for_copy(buffer)?.to_vec())))
    }

    pub fn copy_range(
        &mut self,
        source: &Buffer,
        destination: &mut Buffer,
        from: i32,
        to: i32,
        count: i32,
    ) -> Result<(), &'static str> {
        let input = source.range(from, count)?;
        let output = destination.range(to, count)?;
        if !input.is_empty() {
            self.charge(input.len())?;
            self.writable(destination)?[output].copy_from_slice(&source.0[input]);
        }
        Ok(())
    }

    pub fn write(
        &mut self,
        buffer: &mut Buffer,
        index: i32,
        byte: i32,
    ) -> Result<(), &'static str> {
        let index = buffer.index(index)?;
        let value = u8::try_from(byte).map_err(|_| "byte value must be in 0..255")?;
        self.writable(buffer)?[index] = value;
        Ok(())
    }

    fn writable<'a>(&mut self, buffer: &'a mut Buffer) -> Result<&'a mut [u8], &'static str> {
        if Rc::strong_count(&buffer.0) > 1 {
            self.charge(buffer.0.len())?;
        }
        Ok(Rc::make_mut(&mut buffer.0).as_mut_slice())
    }
}

// Shared by the interpreter and generated Rust. The logical capacity is
// independent of the Vec allocator and survives a session snapshot.
pub const SEQUENCE_CAPACITY: usize = 1024;
pub const SEQUENCE_WORK: usize = 65536;
pub const SEQUENCE_RETAINED: usize = 16384;

#[derive(Clone, Debug, PartialEq)]
pub struct Sequence<T> {
    pub items: Vec<T>,
    pub capacity: usize,
    pub weight: usize,
}

impl Store {
    fn sequence_charge(&mut self, units: usize) -> Result<(), &'static str> {
        if units > SEQUENCE_WORK - self.sequence_work {
            return Err("sequence work exceeded");
        }
        self.sequence_work += units;
        Ok(())
    }

    pub fn sequence<T>(
        &mut self,
        capacity: i32,
        weight: usize,
    ) -> Result<Sequence<T>, &'static str> {
        if !(0..=SEQUENCE_CAPACITY as i32).contains(&capacity) {
            return Err("sequence capacity must be in 0..1024");
        }
        let capacity = capacity as usize;
        self.sequence_charge(1 + capacity * weight)?;
        Ok(Sequence {
            items: Vec::with_capacity(capacity),
            capacity,
            weight,
        })
    }
}

impl<T> Sequence<T> {
    pub fn push(&mut self, state: &mut Store, value: T) -> Result<(), &'static str> {
        if self.items.len() == self.capacity {
            return Err("sequence is full");
        }
        state.sequence_charge(self.weight)?;
        self.items.push(value);
        Ok(())
    }

    pub fn pop(&mut self, state: &mut Store) -> Result<T, &'static str> {
        if self.items.is_empty() {
            return Err("sequence is empty");
        }
        state.sequence_charge(self.weight)?;
        Ok(self.items.pop().unwrap())
    }

    pub fn at(&self, state: &mut Store, index: i32) -> Result<&T, &'static str> {
        let item = self
            .items
            .get(index as usize)
            .ok_or("sequence index out of bounds")?;
        state.sequence_charge(self.weight)?;
        Ok(item)
    }
}

// A map is a private sequence of (owned key, value) entries. The interpreter
// keeps keys in Rc for snapshots. Emitted programs use plain String.
pub const MAP_KEY_BYTES: usize = 1024;
pub const MAP_PROBE_BYTES: usize = 64;

impl<K: std::borrow::Borrow<String>, T> Sequence<(K, T)> {
    pub fn find(&self, state: &mut Store, key: &str) -> Result<Option<usize>, &'static str> {
        if key.len() > MAP_KEY_BYTES {
            return Err("map key exceeds 1024 bytes");
        }
        let probe = 1 + key.len().div_ceil(MAP_PROBE_BYTES);
        for (i, (candidate, _)) in self.items.iter().enumerate() {
            state.sequence_charge(probe)?;
            if candidate.borrow() == key {
                return Ok(Some(i));
            }
        }
        Ok(None)
    }

    pub fn put(&mut self, state: &mut Store, key: K, value: T) -> Result<(), &'static str> {
        // Search even a full map. Replacement never needs another slot.
        if let Some(i) = self.find(state, key.borrow())? {
            state.sequence_charge(self.weight)?;
            self.items[i].1 = value;
            Ok(())
        } else if self.items.len() == self.capacity {
            Err("map is full")
        } else {
            self.push(state, (key, value))
        }
    }

    pub fn get(&self, state: &mut Store, key: &str) -> Result<&T, &'static str> {
        self.lookup(state, key)?.ok_or("missing map key")
    }

    pub fn lookup(&self, state: &mut Store, key: &str) -> Result<Option<&T>, &'static str> {
        let Some(i) = self.find(state, key)? else {
            return Ok(None);
        };
        state.sequence_charge(self.weight)?;
        Ok(Some(&self.items[i].1))
    }

    pub fn remove(&mut self, state: &mut Store, key: &str) -> Result<T, &'static str> {
        let i = self.find(state, key)?.ok_or("missing map key")?;
        // Charge the removed entry and the entire suffix before moving it.
        state.sequence_charge((self.items.len() - i) * self.weight)?;
        Ok(self.items.remove(i).1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_ranges_do_not_even_detach_or_charge_the_saved_buffer() {
        let mut store = Store::default();
        let mut source = store.allocate(3).unwrap();
        store.write(&mut source, 0, 99).unwrap();
        let mut dest = store.allocate(2).unwrap();
        let snapshot = dest.clone();
        store.begin();
        for (from, to, count) in [(2, 0, 2), (0, 1, 2), (0, i32::MIN, 1)] {
            assert_eq!(
                store.copy_range(&source, &mut dest, from, to, count),
                Err("buffer range out of bounds")
            );
            assert!(Rc::ptr_eq(&snapshot.0, &dest.0));
            assert_eq!(dest.read(0), Ok(0));
            assert_eq!(store.work, 0);
        }
        store.copy_range(&source, &mut dest, 0, 0, 1).unwrap();
        assert_eq!(dest.read(0), Ok(99));
        assert_eq!(snapshot.read(0), Ok(0));
        assert_eq!(store.work, 3);
    }

    #[test]
    fn snapshots_detach_once_and_release_their_last_owner() {
        let mut current = Store::default();
        current.initialize([4].into_iter()).unwrap();
        let saved = Rc::downgrade(&current.buffers[0].as_ref().unwrap().0);
        let mut attempt = current.clone();
        attempt.begin();
        let mut b = attempt.take(0).unwrap();
        for index in 0..4 {
            attempt.write(&mut b, index, 7).unwrap();
        }
        assert_eq!(attempt.work, 4);
        assert_eq!(current.buffers[0].as_ref().unwrap().read(0), Ok(0));
        let modified = Rc::downgrade(&b.0);
        attempt.put(0, b);
        current = attempt;
        assert!(saved.upgrade().is_none());
        let replacement = current.allocate(0).unwrap();
        current.put(0, replacement);
        assert!(modified.upgrade().is_none());
    }
}
