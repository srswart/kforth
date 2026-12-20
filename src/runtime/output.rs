pub(crate) const OUTPUT_LIMIT: usize = 8192;

// Shared by the interpreter and generated Rust. Each top-level call owns its text.
#[derive(Default)]
pub struct Output(String);

impl Output {
    pub fn emit(&mut self, scalar: i32) -> Result<(), &'static str> {
        let ch = char::from_u32(scalar as u32).ok_or("EMIT requires a Unicode scalar")?;
        self.append(ch.encode_utf8(&mut [0; 4]))
    }

    pub fn number(&mut self, value: i32) -> Result<(), &'static str> {
        self.append(&format!("{value} "))
    }

    pub fn cr(&mut self) -> Result<(), &'static str> {
        self.append("\n")
    }

    fn append(&mut self, text: &str) -> Result<(), &'static str> {
        if self.0.len() + text.len() > OUTPUT_LIMIT {
            return Err("output exceeds 8 KiB");
        }
        self.0.push_str(text);
        Ok(())
    }

    pub fn pending(&self) -> &str {
        &self.0
    }

    pub fn into_text(self) -> String {
        self.0
    }
}
