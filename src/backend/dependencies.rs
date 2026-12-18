//! Dependencies follow every emitted body, including private token targets.
use super::{Op, Operation, Type, Word};
use crate::checker::Origin;

#[derive(Default)]
pub(super) struct Dependencies {
    pub images: bool,
    pub crc32: bool,
}

impl Dependencies {
    pub fn collect(words: &[Word<'_>]) -> Self {
        let mut used = Self::default();
        for word in words {
            if matches!(word.origin, Origin::Template(_)) {
                continue;
            }
            used.images |= word.inputs.iter().any(|v| v.ty == Type::Image);
            for inst in &word.instructions {
                if let Op::Binding(binding) = inst.op {
                    match binding.op {
                        Operation::Image(_) => used.images = true,
                        Operation::Crc32 => used.crc32 = true,
                    }
                }
            }
        }
        used
    }

    pub fn manifest(&self) -> &'static str {
        if self.crc32 {
            "\n[dependencies]\ncrc = { version = \"=3.4.0\", default-features = false }\n"
        } else {
            ""
        }
    }

    pub fn lockfile(&self) -> &'static str {
        if self.crc32 {
            return include_str!("crc32.lock");
        }
        "version = 4\n\n[[package]]\nname = \"program\"\nversion = \"0.0.0\"\n"
    }
}
