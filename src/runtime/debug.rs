//! Synchronous source stepping in the checked interpreter. A stop borrows
//! the executing thread until the client chooses how to continue.
mod view;
pub use view::*;

use super::{Frame as Slots, Instruction, Machine, Op, Slot, Value, Word, tasks};
use crate::{Span, checker::Origin, repl::storage_entries, syntax::Declaration};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Stop at the next source operation, including inside a callee.
    Into,
    /// Stop at the next operation in this frame or a caller.
    Over,
    /// Stop at the next operation in a caller.
    Out,
    /// Run until a requested pause, error or completion.
    Continue,
    /// Discard the entire candidate submission.
    Abort,
}

/// Implement this trait for breakpoints or use a closure for manual stepping.
pub trait Debugger {
    fn pause_requested(&mut self, _at: &Location) -> bool {
        false
    }
    fn stopped(&mut self, state: &Snapshot) -> Action;
}

impl<F: FnMut(&Snapshot) -> Action> Debugger for F {
    fn stopped(&mut self, state: &Snapshot) -> Action {
        self(state)
    }
}

// The interpreter retains spent slots and leaves holes for untaken branches.
// Only the checker's ordered IDs describe the two logical stacks.
#[derive(Default)]
struct Layout {
    word: Option<usize>,
    data: Vec<Slot>,
    suspended: Vec<Slot>,
    saved: Vec<Slot>,
    previous: Option<(usize, Span)>,
}

impl Layout {
    fn advance(&mut self, inst: &Instruction<'_>) {
        match inst.op {
            Op::Else { .. } | Op::Then | Op::Repeat { .. } | Op::Begin { .. } => return,
            Op::ContractCheck { .. } => {
                self.data = std::mem::take(&mut self.suspended);
                return;
            }
            Op::ToReturn => self.saved.push(inst.inputs[0]),
            Op::FromReturn => {
                self.saved.pop();
            }
            _ => {}
        }
        self.data.truncate(inst.prefix_len);
        // Loop exit destinations only exist on the exit edge.
        if !matches!(inst.op, Op::LoopTest { .. }) {
            self.data.extend_from_slice(&inst.outputs);
        }
    }
}

pub(crate) struct Trace<'a> {
    client: &'a mut dyn Debugger,
    source: &'a str,
    prefix: usize,
    implicit_main: bool,
    stop_depth: Option<usize>,
    declarations: Vec<(String, Declaration)>,
    storage_total: usize,
    current: Layout,
    callers: Vec<(Layout, Frame)>,
}

impl<'a> Trace<'a> {
    pub(crate) fn new(
        client: &'a mut dyn Debugger,
        source: &'a str,
        prefix: usize,
        implicit_main: bool,
        stack: &[Value],
        words: &[Word<'_>],
    ) -> Self {
        // Cache the display window once. Cell contents still come from the
        // current candidate store at each pause.
        let entries = words
            .iter()
            .filter_map(|w| Some((w.path.as_str(), w.declaration?)));
        let storage_total = entries.clone().count();
        let declarations = entries
            .take(WINDOW)
            .map(|(name, kind)| (view::preview(name), kind))
            .collect();
        Self {
            declarations,
            storage_total,
            client,
            source,
            prefix,
            implicit_main,
            stop_depth: Some(usize::MAX),
            current: Layout {
                data: stack
                    .iter()
                    .enumerate()
                    .map(|(id, v)| Slot { id, ty: v.ty() })
                    .collect(),
                ..Layout::default()
            },
            callers: vec![],
        }
    }

    fn location(&self, words: &[Word<'_>], span: &Span) -> Location {
        let word = self.current.word.map(|id| &words[id]);
        let (file, source, offset) = if word.is_some_and(|w| matches!(w.origin, Origin::Library)) {
            (File::Standard, include_str!("../checker/standard.kf"), 0)
        } else if self.implicit_main {
            (File::Input, self.source, 0)
        } else if span.start < self.prefix {
            (File::Dictionary, self.source, 0)
        } else {
            (File::Input, self.source, self.prefix)
        };
        Location {
            file,
            span: span.start - offset..span.end - offset,
            token: view::preview(&source[span.clone()]),
        }
    }

    fn frame(&self, words: &[Word<'_>], slots: &Slots, at: Location, len: usize) -> Frame {
        let word = self.current.word.map(|id| &words[id]);
        let generated = word.and_then(|w| match &w.origin {
            Origin::Generated {
                invocation,
                definition,
                argument,
                ..
            } => Some(Generation {
                invocation: self.location(words, invocation),
                definition: self.location(words, definition),
                argument: self.location(words, argument),
            }),
            _ => None,
        });
        Frame {
            word: word.map_or_else(|| "<input>".into(), |w| view::preview(&w.path)),
            at,
            generated,
            data: Stack::read(&self.current.data[..len], slots),
            returns: Stack::read(&self.current.saved, slots),
        }
    }

    fn snapshot(
        &self,
        machine: &Machine<'_, '_, '_>,
        slots: &Slots,
        at: Location,
        remaining: usize,
    ) -> Snapshot {
        let mut frames: Vec<_> = self
            .callers
            .iter()
            .skip(usize::from(self.implicit_main))
            .map(|(_, frame)| frame.clone())
            .collect();
        frames.push(self.frame(machine.words, slots, at, self.current.data.len()));
        let entries = self
            .declarations
            .iter()
            .map(|(name, kind)| (name.as_str(), *kind));
        let storage = storage_entries(machine.storage, entries).collect();
        Snapshot {
            frames,
            storage,
            storage_total: self.storage_total,
            output: machine.output.pending().into(),
            remaining,
        }
    }

    pub(super) fn before(
        &mut self,
        machine: &Machine<'_, '_, '_>,
        slots: &Slots,
        pc: usize,
        inst: &Instruction<'_>,
    ) -> Result<(), &'static str> {
        match inst.op {
            Op::ContractStart => {
                self.current.suspended = std::mem::take(&mut self.current.data);
                return Ok(());
            }
            Op::ReadSlot { snapshot: true, .. } => return Ok(()),
            _ => {}
        }
        // A joined worker can have spent the last available charge. Leave
        // reporting exhaustion to the ordinary interpreter, without a phantom stop.
        let remaining = tasks::remaining();
        if remaining == 0 {
            return Ok(());
        }
        // Consecutive instructions of an inlined recipe share a source site.
        // Re-entering a loop at the same site must still allow another stop.
        let repeated = self
            .current
            .previous
            .as_ref()
            .is_some_and(|(last, span)| *last + 1 == pc && *span == inst.span);
        self.current.previous = Some((pc, inst.span.clone()));
        if !repeated && !(self.implicit_main && self.current.word.is_none()) {
            let at = self.location(machine.words, &inst.span);
            let depth = self.callers.len();
            if self.stop_depth.is_some_and(|d| depth <= d)
                || tasks::with_budget_saved(|| self.client.pause_requested(&at))
            {
                let state = self.snapshot(machine, slots, at, remaining);
                self.stop_depth = match tasks::with_budget_saved(|| self.client.stopped(&state)) {
                    Action::Into => Some(usize::MAX),
                    Action::Over => Some(depth),
                    Action::Out => depth.checked_sub(1),
                    Action::Continue => None,
                    Action::Abort => return Err("debug session aborted"),
                };
            }
        }
        self.current.advance(inst);
        Ok(())
    }

    // Apply a parallel copy once, including permutations across the two stacks.
    pub(super) fn transfer(&mut self, from: &[Slot], to: &[Slot]) {
        if from.is_empty() {
            return;
        }
        let destinations: std::collections::HashMap<_, _> =
            from.iter().zip(to).map(|(a, b)| (a.id, *b)).collect();
        for item in self.current.data.iter_mut().chain(&mut self.current.saved) {
            if let Some(next) = destinations.get(&item.id) {
                *item = *next;
            }
        }
    }

    pub(super) fn enter(
        &mut self,
        words: &[Word<'_>],
        index: usize,
        slots: &Slots,
        inst: &Instruction<'_>,
    ) {
        let caller = self.frame(
            words,
            slots,
            self.location(words, &inst.span),
            inst.prefix_len,
        );
        let child = Layout {
            word: Some(index),
            data: words[index].inputs.clone(),
            ..Layout::default()
        };
        self.callers
            .push((std::mem::replace(&mut self.current, child), caller));
    }

    pub(super) fn leave(&mut self) {
        self.current = self.callers.pop().unwrap().0;
    }
}
