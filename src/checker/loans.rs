//! A reference lives until kforth consumes it, even if Rust could end its use sooner.

use super::{Op, Value};
use crate::{Diagnostic, Span};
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
            Op::Len | Op::Push | Op::Drop => self.release(args[0].id),
            Op::Image(_) => {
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
