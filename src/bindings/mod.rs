//! The closed set of Rust calls available to kforth programs.
mod crc32;
pub mod ui;
use crate::syntax::{Resource, Type};
pub(crate) use crc32::checksum;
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

/// Every variant requires an interpreter arm and a code generation arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Image(ImageOp),
    Crc32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    Fixed,
    SamplePixels,
    ImagePixels,
    TextBytes,
}

/// Owner inputs move. Reference inputs consume just the indicated loan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub name: &'static str,
    pub op: Operation,
    pub work: Work,
    /// Diagnostic for a failed call. None means the algorithm is infallible.
    pub failure: Option<&'static str>,
    pub inputs: &'static [Type],
    pub output: Option<Type>,
    pub help: &'static str,
}

impl Binding {
    const fn new(name: &'static str, op: Operation, help: &'static str) -> Self {
        use ImageOp::*;
        let (inputs, output, work, failure): (&'static [Type], _, _, _) = match op {
            Operation::Crc32 => (
                &[Type::Shared(Resource::String)],
                Some(Type::I32),
                Work::TextBytes,
                None,
            ),
            Operation::Image(Sample) => (&[], Some(Type::Image), Work::SamplePixels, None),
            Operation::Image(Grayscale) => {
                (&[Type::Image], Some(Type::Image), Work::ImagePixels, None)
            }
            Operation::Image(Invert) => (&[WRITE], None, Work::ImagePixels, None),
            Operation::Image(Width | Height) => (&[READ], Some(Type::I32), Work::Fixed, None),
            Operation::Image(Red) => (
                &[READ, Type::I32, Type::I32],
                Some(Type::I32),
                Work::Fixed,
                Some("pixel coordinates out of bounds"),
            ),
        };
        Self {
            name,
            op,
            help,
            inputs,
            output,
            work,
            failure,
        }
    }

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
    Binding::new(
        "sample",
        Operation::Image(ImageOp::Sample),
        "Create a 256×256 image with four colored quadrants.",
    ),
    Binding::new(
        "grayscale",
        Operation::Image(ImageOp::Grayscale),
        "Convert to grayscale and return the image.",
    ),
    Binding::new(
        "invert",
        Operation::Image(ImageOp::Invert),
        "Flip all integer bits or invert RGB through an exclusive image borrow. Preserve alpha.",
    ),
    Binding::new(
        "width",
        Operation::Image(ImageOp::Width),
        "Read the width in pixels.",
    ),
    Binding::new(
        "height",
        Operation::Image(ImageOp::Height),
        "Read the height in pixels.",
    ),
    Binding::new(
        "red",
        Operation::Image(ImageOp::Red),
        "Read the red channel at x, y from the top left.",
    ),
];

pub fn all() -> impl Iterator<Item = &'static Binding> {
    static CRC32: Binding = Binding::new(
        "crc32",
        Operation::Crc32,
        "Compute CRC-32/ISO-HDLC over UTF-8 bytes. Keep the owner and return the bits as a signed cell.",
    );
    IMAGES.iter().chain([&CRC32])
}

#[cfg(test)]
mod tests;
