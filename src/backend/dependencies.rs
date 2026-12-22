//! Dependencies follow every emitted body, including private token targets.
use super::{Op, Operation, Type, Word};

#[derive(Default)]
pub(super) struct Dependencies {
    pub images: bool,
    pub operations: Vec<Operation>,
    pub clone_image: bool,
}

impl Dependencies {
    pub fn collect(words: &[Word<'_>]) -> Self {
        let mut used = Self::default();
        for word in words {
            used.images |= word.has_variant_payload(Type::Image);
            if !word.emitted() {
                continue;
            }
            used.images |= word.inputs.iter().any(|v| v.ty == Type::Image);
            for inst in &word.instructions {
                if let Op::Binding(binding) = inst.op {
                    used.images |= matches!(binding.op, Operation::Image(_));
                    if !used.operations.contains(&binding.op) {
                        used.operations.push(binding.op);
                    }
                } else if inst.op == Op::Clone && inst.inputs[0].ty == Type::Image {
                    used.clone_image = true;
                }
            }
        }
        used
    }

    pub fn crc32(&self) -> bool {
        self.operations.contains(&Operation::Crc32)
    }

    pub fn manifest(&self) -> &'static str {
        if self.crc32() {
            "\n[dependencies]\ncrc = { version = \"=3.4.0\", default-features = false }\n"
        } else {
            ""
        }
    }

    pub fn lockfile(&self) -> &'static str {
        if self.crc32() {
            return include_str!("crc32.lock");
        }
        "version = 4\n\n[[package]]\nname = \"program\"\nversion = \"0.0.0\"\n"
    }
}
