//! Flatten checked records into private i32 locals in declaration order.
//! There is no runtime record allocation or dynamic type dispatch.
use super::{Type, Value, Word, global, values};
use crate::{checker::Origin, syntax::Resource};
use std::{collections::HashMap, iter, ops::Range};
use wasm_encoder::{GlobalSection, InstructionSink};

// Inline workers leave their result in the locals of the task value. This
// includes every leaf when a handle crosses a branch or a loop back edge.
fn payload(value: Value) -> Type {
    match value.ty {
        Type::Task(t) => t.ty(),
        ty => ty,
    }
}

struct Layout {
    fields: Vec<Range<usize>>,
    leaves: Vec<Type>,
}

pub(super) struct Records<'a> {
    layouts: HashMap<&'a str, Layout>,
}

impl<'a> Records<'a> {
    pub fn new(words: &'a [Word<'_>]) -> Self {
        let mut records = Self {
            layouts: HashMap::new(),
        };
        // A constructor can mention only earlier records. Use the canonical,
        // qualified type from the checker, including for fields in libraries.
        for word in words
            .iter()
            .filter(|w| matches!(w.origin, Origin::Record(_) | Origin::Enum(_)))
        {
            if let Origin::Enum(variants) = &word.origin {
                // Copyable variants contain only integer leaves. Reserve room for
                // the widest payload and one private discriminant.
                let width = variants
                    .iter()
                    .filter_map(|v| v.payload)
                    .map(|ty| records.leaves(&ty).len())
                    .max()
                    .unwrap_or(0);
                records.layouts.insert(
                    &word.path,
                    Layout {
                        fields: vec![],
                        leaves: vec![Type::I32; width + 1],
                    },
                );
                continue;
            }
            let mut fields = Vec::new();
            let mut leaves = Vec::new();
            for input in &word.inputs {
                let start = leaves.len();
                leaves.extend_from_slice(&records.leaves(&input.ty));
                fields.push(start..leaves.len());
            }
            records
                .layouts
                .insert(&word.path, Layout { fields, leaves });
        }
        records
    }

    fn layout(&self, value: Value) -> Option<&Layout> {
        match payload(value) {
            Type::Record(r) | Type::Shared(Resource::Record(r)) => Some(&self.layouts[r.name()]),
            _ => None,
        }
    }

    pub fn leaves<'b>(&'b self, ty: &'b Type) -> std::borrow::Cow<'b, [Type]> {
        match ty {
            Type::Record(r) => (&self.layouts[r.name()].leaves[..]).into(),
            Type::Optional(t) => {
                let mut leaves = vec![Type::I32; ty.option_depth()];
                leaves.extend_from_slice(&self.leaves(&t.base()));
                leaves.into()
            }
            _ => std::slice::from_ref(ty).into(),
        }
    }

    pub fn frame(&self, word: &Word<'_>, globals: &mut GlobalSection, scratch: u32) -> Frame<'_> {
        let slots = values(word).map(|v| v.id + 1).max().unwrap_or(0);
        let mut frame = Frame {
            records: self,
            scratch,
            extra: vec![0..0; slots],
            end: slots as u32,
        };
        for &v in values(word) {
            let width = match payload(v) {
                Type::Optional(t) | Type::Shared(Resource::Optional(t)) => {
                    self.leaves(&Type::Optional(t)).len()
                }
                _ => self.layout(v).map_or(1, |l| l.leaves.len()),
            };
            if width > 1 && frame.extra[v.id].is_empty() {
                let start = frame.end;
                frame.end += width as u32 - 1;
                frame.extra[v.id] = start..frame.end;
            }
        }
        // Calls share one bank. Inputs are saved before the body runs, so
        // nested calls can immediately reuse every global for their own fields.
        let count = frame
            .tails(&word.inputs)
            .count()
            .max(frame.tails(word.output.as_slice()).count());
        while globals.len() < scratch + count as u32 {
            global(globals, 0);
        }
        frame
    }
}

// The first leaf stays at the checked local ID, even for one-field records.
// A logical value always counts once for depth and the private function ABI.
pub(super) struct Frame<'a> {
    pub records: &'a Records<'a>,
    scratch: u32,
    extra: Vec<Range<u32>>,
    pub end: u32,
}

impl Frame<'_> {
    pub fn locals(&self, v: Value) -> impl DoubleEndedIterator<Item = u32> {
        iter::once(v.id as u32).chain(self.extra[v.id].clone())
    }

    fn tails<'a>(&'a self, args: &'a [Value]) -> impl Iterator<Item = u32> + 'a {
        args.iter().flat_map(|v| self.extra[v.id].clone())
    }

    // Wasm MVP permits just one result. Send the other leaves immediately
    // before call/return, and receive them before any other call can run.
    pub fn send(&self, out: &mut InstructionSink<'_>, values: &[Value]) {
        for (global, local) in (self.scratch..).zip(self.tails(values)) {
            out.local_get(local).global_set(global);
        }
    }

    pub fn receive(&self, out: &mut InstructionSink<'_>, values: &[Value]) {
        for (global, local) in (self.scratch..).zip(self.tails(values)) {
            out.global_get(global).local_set(local);
        }
    }

    pub fn transfer(&self, out: &mut InstructionSink<'_>, from: Value, to: Value) {
        for (src, dst) in self.locals(from).zip(self.locals(to)) {
            out.local_get(src).local_set(dst);
        }
    }

    pub fn pack(&self, out: &mut InstructionSink<'_>, inputs: &[Value], result: Value) {
        let sources = inputs.iter().flat_map(|&v| self.locals(v));
        for (src, dst) in sources.zip(self.locals(result)) {
            out.local_get(src).local_set(dst);
        }
    }

    // Consuming one field discards all siblings, including nested strings.
    // A shared projection copies a checked copyable field and keeps every owner.
    pub fn project(
        &self,
        out: &mut InstructionSink<'_>,
        source: Value,
        field: Option<usize>,
        outputs: &[Value],
        release: impl Fn(&mut InstructionSink<'_>, u32),
    ) {
        let layout = self.records.layout(source).unwrap();
        let kept = field.map_or(0..layout.leaves.len(), |i| layout.fields[i].clone());
        let mut destinations = outputs.iter().flat_map(|&v| self.locals(v));
        for (i, src) in self.locals(source).enumerate() {
            if kept.contains(&i) {
                out.local_get(src).local_set(destinations.next().unwrap());
            } else if matches!(source.ty, Type::Record(_)) && layout.leaves[i] == Type::String {
                release(out, src);
            }
        }
    }

    pub fn visit_strings(&self, source: Value, mut visit: impl FnMut(u32)) {
        let ty = payload(source);
        for (ty, local) in self.records.leaves(&ty).iter().zip(self.locals(source)) {
            if *ty == Type::String {
                visit(local);
            }
        }
    }
}
