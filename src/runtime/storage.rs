// Shared by the interpreter and generated Rust. Locations are typed by the
// checker. A slot index is internal and never a host address.
use std::rc::Rc;

pub const MAX_BUFFER: usize = 1024 * 1024;
const WORK: usize = 4 * MAX_BUFFER;

// Rust snapshots may share the allocation. The language's explicit CLONE
// always goes through Store::copy_buffer and pays for a new allocation.
#[derive(Clone, Debug, PartialEq)]
pub struct Buffer(Rc<Vec<u8>>);

impl Buffer {
    pub fn len(&self) -> i32 {
        self.0.len() as i32
    }

    fn index(&self, index: i32) -> Result<usize, &'static str> {
        if !(0..self.len()).contains(&index) {
            return Err("buffer index out of bounds");
        }
        Ok(index as usize)
    }

    pub fn read(&self, index: i32) -> Result<i32, &'static str> {
        Ok(i32::from(self.0[self.index(index)?]))
    }
}

#[derive(Clone, Default)]
pub struct Store {
    pub cells: Vec<i32>,
    work: usize,
}

impl Store {
    pub fn begin(&mut self) {
        self.work = 0;
    }

    fn charge(&mut self, bytes: usize) -> Result<(), &'static str> {
        if bytes > WORK - self.work {
            return Err("buffer work exceeds 4 MiB");
        }
        self.work += bytes;
        Ok(())
    }

    pub fn allocate(&mut self, length: i32) -> Result<Buffer, &'static str> {
        if !(0..=MAX_BUFFER as i32).contains(&length) {
            return Err("buffer length must be in 0..1048576");
        }
        self.charge(length as usize)?;
        Ok(Buffer(Rc::new(vec![0; length as usize])))
    }

    pub fn copy_buffer(&mut self, buffer: &Buffer) -> Result<Buffer, &'static str> {
        self.charge(buffer.0.len())?;
        Ok(Buffer(Rc::new(buffer.0.as_ref().clone())))
    }

    pub fn write(
        &mut self,
        buffer: &mut Buffer,
        index: i32,
        byte: i32,
    ) -> Result<(), &'static str> {
        let index = buffer.index(index)?;
        let value = u8::try_from(byte).map_err(|_| "byte value must be in 0..255")?;
        if Rc::strong_count(&buffer.0) > 1 {
            self.charge(buffer.0.len())?;
        }
        Rc::make_mut(&mut buffer.0)[index] = value;
        Ok(())
    }
}
