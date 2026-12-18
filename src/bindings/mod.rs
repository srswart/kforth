//! The closed set of Rust calls available to kforth programs.
use crate::syntax::{Resource, Type};
pub use kforth_image::Image;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageOp {
    Sample,
    Grayscale,
    Invert,
    Width,
    Height,
    Red,
}

/// Owner inputs move. Reference inputs consume just the indicated loan.
#[derive(Debug, PartialEq, Eq)]
pub struct Binding {
    pub name: &'static str,
    pub op: ImageOp,
    pub inputs: &'static [Type],
    pub output: Option<Type>,
    pub help: &'static str,
}

impl Binding {
    pub fn effect(&self) -> String {
        let mut terms: Vec<_> = self.inputs.iter().map(Type::to_string).collect();
        terms.push("--".into());
        if let Some(ty) = self.output {
            terms.push(ty.to_string());
        }
        terms.join(" ")
    }
}

const READ: Type = Type::Shared(Resource::Image);
const WRITE: Type = Type::Exclusive(Resource::Image);

pub const IMAGES: &[Binding] = &[
    Binding {
        name: "sample",
        op: ImageOp::Sample,
        inputs: &[],
        output: Some(Type::Image),
        help: "Create a 256×256 image with four colored quadrants.",
    },
    Binding {
        name: "grayscale",
        op: ImageOp::Grayscale,
        inputs: &[Type::Image],
        output: Some(Type::Image),
        help: "Convert to grayscale and return the image.",
    },
    Binding {
        name: "invert",
        op: ImageOp::Invert,
        inputs: &[WRITE],
        output: None,
        help: "Flip all integer bits or invert RGB through an exclusive image borrow. Preserve alpha.",
    },
    Binding {
        name: "width",
        op: ImageOp::Width,
        inputs: &[READ],
        output: Some(Type::I32),
        help: "Read the width in pixels.",
    },
    Binding {
        name: "height",
        op: ImageOp::Height,
        inputs: &[READ],
        output: Some(Type::I32),
        help: "Read the height in pixels.",
    },
    Binding {
        name: "red",
        op: ImageOp::Red,
        inputs: &[READ, Type::I32, Type::I32],
        output: Some(Type::I32),
        help: "Read the red channel at x, y from the top left.",
    },
];

#[test]
fn bindings_have_unique_names_and_operations() {
    for (i, word) in IMAGES.iter().enumerate() {
        assert!(
            IMAGES[..i]
                .iter()
                .all(|w| w.name != word.name && w.op != word.op)
        );
        assert!(!crate::checker::BUILTINS.iter().any(|w| w.0 == word.name));
    }
}
#[cfg(test)]
mod tests;
