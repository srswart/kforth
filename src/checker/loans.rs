//! A reference lives until kforth consumes it, even if Rust could end its use sooner.

use super::{Op, Value};
use crate::{Diagnostic, Span};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone)]
struct Loan {
    exclusive: bool,
    site: Span,
}

impl Loan {
    fn conflict(&self, span: &Span, message: &str) -> Diagnostic {
        let mut error = Diagnostic::new(span.clone(), message);
        error.borrow_span = Some(self.site.clone());
        error
    }
}

#[derive(Clone, Default)]
pub(super) struct Loans {
    // (owner ID, reference ID) groups each owner's loans in creation order.
    active: BTreeMap<(usize, usize), Loan>,
    owner_of: HashMap<usize, usize>,
}

impl Loans {
    pub(super) fn check_use(
        &self,
        op: Op<'_>,
        args: &[Value],
        span: &Span,
    ) -> Result<(), Diagnostic> {
        if matches!(op, Op::Swap | Op::ToReturn | Op::FromReturn) {
            return Ok(());
        }
        if op == Op::Drop && args[0].ty.linear() {
            return Err(Diagnostic::new(
                span.clone(),
                "cannot drop a task or endpoint, use join or close",
            ));
        }
        for owner in args.iter().filter(|arg| arg.ty.resource().is_some()) {
            let range = (owner.id, 0)..=(owner.id, usize::MAX);
            let Some((_, loan)) = self.active.range(range).next() else {
                continue;
            };
            let ty = owner.ty;
            let verb = match op {
                Op::Borrow if !loan.exclusive => continue,
                Op::Borrow => {
                    return Err(
                        loan.conflict(span, &format!("cannot share a mutably borrowed {ty}"))
                    );
                }
                Op::BorrowMut => {
                    return Err(loan.conflict(
                        span,
                        &format!("cannot borrow a {ty} exclusively while already borrowed"),
                    ));
                }
                Op::Drop => "drop",
                Op::Clone => "clone",
                Op::Dup => "duplicate",
                _ => "move",
            };
            return Err(loan.conflict(span, &format!("cannot {verb} a borrowed {ty}")));
        }
        Ok(())
    }

    pub(super) fn update(&mut self, op: Op<'_>, args: &[Value], outputs: &[Value], span: &Span) {
        match op {
            Op::Borrow | Op::BorrowMut => {
                let owner = args[0].id;
                let reference = outputs[1].id;
                self.owner_of.insert(reference, owner);
                self.active.insert(
                    (owner, reference),
                    Loan {
                        exclusive: op == Op::BorrowMut,
                        site: span.clone(),
                    },
                );
            }
            Op::Field { .. }
            | Op::Sequence { .. }
            | Op::SequenceLen
            | Op::ReadByte
            | Op::WriteByte
            | Op::BufferLen
            | Op::Utf8Bytes
            | Op::Utf8Byte
            | Op::Utf8Prefix
            | Op::Len
            | Op::Push
            | Op::Drop => self.release(args[0].id),
            Op::CopyBytes | Op::ByteSpan => {
                self.release(args[0].id);
                self.release(args[1].id);
            }
            Op::Binding(_) => {
                for arg in args {
                    self.release(arg.id);
                }
            }
            _ => {}
        }
    }

    fn release(&mut self, reference: usize) {
        if let Some(owner) = self.owner_of.remove(&reference) {
            self.active.remove(&(owner, reference));
        }
    }

    /// An existing reference can cross a join only with its original owner.
    /// Moving either to a new result ID would invalidate the frame slot it names.
    pub(super) fn check_join<'a>(
        &self,
        other: &Self,
        pairs: impl Iterator<Item = (&'a Value, &'a Value)>,
        end: &Span,
        context: &str,
    ) -> Result<(), Diagnostic> {
        for (a, b) in [(self, other), (other, self)] {
            for (key, loan) in &a.active {
                if !b.active.contains_key(key) {
                    return Err(
                        loan.conflict(end, &format!("{context} leave different live loans"))
                    );
                }
            }
        }
        for (a, b) in pairs {
            if a == b {
                continue;
            }
            for v in [a, b] {
                let owner = self.owner_of.get(&v.id).copied().unwrap_or(v.id);
                if let Some((_, loan)) = self.active.range((owner, 0)..=(owner, usize::MAX)).next()
                {
                    return Err(loan.conflict(
                        end,
                        &format!("{context} disagree on the position of a live loan or its owner"),
                    ));
                }
            }
        }
        Ok(())
    }

    /// A borrow made in the test cannot escape its iteration through WHILE.
    pub(super) fn check_exit(&self, entry: &Self, marker: &Span) -> Result<(), Diagnostic> {
        for (key, loan) in &self.active {
            if !entry.active.contains_key(key) {
                return Err(loan.conflict(marker, "end the new loan before WHILE"));
            }
        }
        Ok(())
    }

    pub(super) fn finish(&self, end: &Span) -> Result<(), Diagnostic> {
        if let Some(loan) = self.active.values().next() {
            return Err(loan.conflict(
                end,
                "borrow cannot escape a word, consume or drop the reference",
            ));
        }
        Ok(())
    }
}
