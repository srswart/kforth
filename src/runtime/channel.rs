// One owner per endpoint. Only the scheduler touches this queue. A worker
// contributes a future result, never a reference to the pipe.
use super::tasks;
use std::{cell::RefCell, rc::Rc};

type Outcome<T> = Result<T, &'static str>;

pub enum Message<'s, T> {
    Value(T),
    Worker(tasks::Job<'s, T>),
}

impl<T> Message<'_, T> {
    fn resolve(self) -> Outcome<T> {
        match self {
            Self::Value(value) => Ok(value),
            Self::Worker(job) => job.join(),
        }
    }
}

struct Pipe<'s, T> {
    slot: Option<Message<'s, T>>,
    blocked: Option<Message<'s, T>>,
    sending: Option<tasks::Ticket>,
    receiver_closed: bool,
    sender_closed: bool,
}

pub struct Port<'s, T>(Rc<RefCell<Pipe<'s, T>>>);

impl<'s, T> Port<'s, T> {
    pub fn pair(first: Message<'s, T>) -> (Self, Self) {
        let pipe = Rc::new(RefCell::new(Pipe {
            slot: Some(first),
            blocked: None,
            sending: None,
            sender_closed: false,
            receiver_closed: false,
        }));
        (Self(pipe.clone()), Self(pipe))
    }

    pub fn send(&self, message: Message<'s, T>) -> Outcome<()> {
        let mut pipe = self.0.borrow_mut();
        if pipe.receiver_closed {
            return Err("channel receiver closed");
        }
        pipe.sending = Some(tasks::reserve()?);
        if pipe.slot.is_some() {
            pipe.blocked = Some(message);
        } else {
            pipe.slot = Some(message);
        }
        Ok(())
    }

    pub fn recv(&self) -> Outcome<T> {
        let mut pipe = self.0.borrow_mut();
        let Some(first) = pipe.slot.take() else {
            return Err(if pipe.sender_closed {
                "channel sender closed"
            } else {
                "channel deadlock: no sender can run"
            });
        };
        pipe.slot = pipe.blocked.take();
        drop(pipe);
        first.resolve()
    }

    pub fn join(&self) -> Outcome<()> {
        let mut pipe = self.0.borrow_mut();
        if pipe.blocked.is_some() {
            return Err("channel deadlock: receive before joining the blocked sender");
        }
        if pipe.sending.take().is_none() {
            return Err("channel receiver closed during send");
        }
        Ok(())
    }

    pub fn close(&self, receiver: bool) -> Outcome<()> {
        self.close_with(receiver, |_| Ok(()))
    }

    pub fn close_with(
        &self,
        receiver: bool,
        mut discard: impl FnMut(T) -> Outcome<()>,
    ) -> Outcome<()> {
        let mut pipe = self.0.borrow_mut();
        if receiver {
            pipe.receiver_closed = true;
            // Wake a blocked send with an error. A completed send stays
            // joinable even when the recipient discards its message.
            if pipe.blocked.is_some() {
                pipe.sending.take();
            }
            let discarded = [pipe.slot.take(), pipe.blocked.take()];
            drop(pipe);
            for message in discarded.into_iter().flatten() {
                discard(message.resolve()?)?;
            }
        } else {
            pipe.sender_closed = true;
        }
        Ok(())
    }
}
