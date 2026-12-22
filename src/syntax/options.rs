//! Inline option types keep checked and retained values independent of source lifetimes.
use super::{RecordType, SequenceType, Type};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Base {
    Integer,
    String,
    Image,
    Buffer,
    Record(RecordType),
    Sequence(SequenceType),
    Parameter(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptionType {
    base: Base,
    depth: u8,
}

impl OptionType {
    pub(crate) fn wrap(ty: Type) -> Option<Self> {
        let base = match ty {
            Type::I32 => Base::Integer,
            Type::String => Base::String,
            Type::Image => Base::Image,
            Type::Buffer => Base::Buffer,
            Type::Record(r) => Base::Record(r),
            Type::Sequence(s) => Base::Sequence(s),
            Type::Parameter(n) => Base::Parameter(n),
            Type::Optional(inner) => {
                return (inner.width() < 64).then(|| Self {
                    depth: inner.depth + 1,
                    ..inner
                });
            }
            _ => return None,
        };
        let result = Self { base, depth: 1 };
        (result.width() <= 64).then_some(result)
    }

    pub(crate) fn base(self) -> Type {
        match self.base {
            Base::Integer => Type::I32,
            Base::String => Type::String,
            Base::Buffer => Type::Buffer,
            Base::Image => Type::Image,
            Base::Record(r) => Type::Record(r),
            Base::Sequence(s) => Type::Sequence(s),
            Base::Parameter(n) => Type::Parameter(n),
        }
    }

    pub(crate) fn payload(self) -> Type {
        if self.depth == 1 {
            self.base()
        } else {
            Type::Optional(Self {
                depth: self.depth - 1,
                ..self
            })
        }
    }

    pub(crate) fn width(self) -> u8 {
        self.depth + self.base().layout_width()
    }
}

impl Type {
    pub(crate) fn builtin_type(name: &str) -> Option<Type> {
        match name.to_ascii_lowercase().as_str() {
            "i32" => Some(Self::I32),
            "string" => Some(Self::String),
            "image" => Some(Self::Image),
            "buffer" => Some(Self::Buffer),
            _ => None,
        }
    }

    pub(crate) fn parameter_index(name: &str) -> Option<u8> {
        let [letter] = name.as_bytes() else {
            return None;
        };
        let letter = letter.to_ascii_uppercase();
        (b'T'..=b'V').contains(&letter).then(|| letter - b'T')
    }

    pub(crate) fn layout_width(self) -> u8 {
        match self {
            Self::Record(r) => r.size,
            Self::Optional(t) => t.width(),
            _ => 1,
        }
    }

    pub(crate) fn base_type(self) -> Self {
        match self {
            Self::Optional(t) => t.base(),
            other => other,
        }
    }

    pub(crate) fn parameter(self) -> Option<u8> {
        match self.base_type() {
            Self::Parameter(i) => Some(i),
            _ => None,
        }
    }

    pub(crate) fn with_options(mut self, depth: usize) -> Option<Self> {
        for _ in 0..depth {
            self = Self::Optional(OptionType::wrap(self)?);
        }
        Some(self)
    }

    pub(crate) fn option_depth(self) -> usize {
        match self {
            Self::Optional(t) => t.depth as usize,
            _ => 0,
        }
    }
}
