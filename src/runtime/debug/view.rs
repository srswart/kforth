//! Detached display data. Never put a runtime value or a job in a snapshot.
use super::super::{Frame as Slots, Value};
use crate::{Span, checker::Value as Slot, repl::StorageInfo, syntax::Type};

/// Maximum number of visible entries per stack and in the storage list.
pub const WINDOW: usize = 32;
const PREVIEW: usize = 80;

pub(super) fn preview(text: &str) -> String {
    match text.char_indices().nth(PREVIEW) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum File {
    Input,
    Dictionary,
    Standard,
}

/// Half-open UTF-8 byte offsets in the specified source. Long spellings are abbreviated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub file: File,
    pub span: Span,
    pub token: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generation {
    pub invocation: Location,
    pub definition: Location,
    pub argument: Location,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Logical slot in this frame. Valid only at this stop.
    pub slot: usize,
    pub ty: Type,
    pub display: String,
    /// For a loan, the owning slot in the same frame, even if outside the window.
    pub owner: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    pub total: usize,
    /// Top window in bottom-to-top order.
    pub items: Vec<Item>,
}

impl Stack {
    pub(super) fn read(layout: &[Slot], slots: &Slots) -> Self {
        let total = layout.len();
        let items = layout[total.saturating_sub(WINDOW)..]
            .iter()
            .map(|slot| {
                let value = slots[slot.id].as_ref().expect("live checked slot");
                let display = match value {
                    Value::Int(n) => n.to_string(),
                    Value::Owned(s) => format!("{:?}", preview(s)),
                    Value::Text(s) => format!("{:?}", preview(s)),
                    Value::Reference(id) => format!("{} → slot {id}", slot.ty),
                    Value::Buffer(b) => format!("{} bytes {:?}", b.len(), b.preview()),
                    Value::Image(img) => format!("{}×{} RGBA8", img.width(), img.height()),
                    Value::Optional(_, v) => {
                        format!("{}.{}", slot.ty, if v.is_some() { "Some" } else { "None" })
                    }
                    Value::Record(r, fields) => format!("{} ({} fields)", r.name(), fields.len()),
                    Value::Map(t, map) => {
                        format!("{}({}/{})", t.name(), map.items.len(), map.capacity)
                    }
                    Value::Sequence(t, seq) => {
                        format!("{}({}/{})", t.name(), seq.items.len(), seq.capacity)
                    }
                    Value::Cell(id) | Value::BufferCell(id) => format!("{} #{id}", slot.ty),
                    Value::Task(_) | Value::Port(_) | Value::Handle(_) => slot.ty.to_string(),
                    Value::Token { target, .. } => format!("xt #{target}"),
                };
                Item {
                    slot: slot.id,
                    ty: slot.ty,
                    display,
                    owner: match value {
                        Value::Reference(id) => Some(*id),
                        _ => None,
                    },
                }
            })
            .collect();
        Self { total, items }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub word: String,
    pub at: Location,
    pub generated: Option<Generation>,
    pub data: Stack,
    pub returns: Stack,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    /// Outermost caller first. Suspended callers show only their unpassed prefix.
    pub frames: Vec<Frame>,
    pub storage: Vec<StorageInfo>,
    pub storage_total: usize,
    /// Pending console text, subject to the ordinary output limit.
    pub output: String,
    /// Remaining shared instruction allowance at this stop, before the next charge.
    pub remaining: usize,
}

impl Snapshot {
    pub fn active(&self) -> &Frame {
        self.frames.last().expect("a stop has an active frame")
    }
}
