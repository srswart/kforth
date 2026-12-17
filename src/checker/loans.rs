//! A reference lives until kforth consumes it, even if Rust could end its use sooner.

use super::{Op, Value};
use crate::{Diagnostic, Span, syntax::Type};
use std::collections::{BTreeMap, HashMap};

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

#[derive(Default)]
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
        if op == Op::Swap {
            return Ok(());
        }
        for owner in args.iter().filter(|arg| arg.ty == Type::String) {
            let range = (owner.id, 0)..=(owner.id, usize::MAX);
            let Some((_, loan)) = self.active.range(range).next() else {
                continue;
            };
            let error = match op {
                Op::Borrow if !loan.exclusive => continue,
                Op::Borrow => "cannot share a mutably borrowed String",
                Op::BorrowMut => "cannot borrow a String exclusively while already borrowed",
                Op::Drop => "cannot drop a borrowed String",
                Op::Clone => "cannot clone a borrowed String",
                Op::Dup => "cannot duplicate a borrowed String",
                _ => "cannot move a borrowed String",
            };
            return Err(loan.conflict(span, error));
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
            Op::Len | Op::Push | Op::Drop => {
                let reference = args[0].id;
                if let Some(owner) = self.owner_of.remove(&reference) {
                    self.active.remove(&(owner, reference));
                }
            }
            _ => {}
        }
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
