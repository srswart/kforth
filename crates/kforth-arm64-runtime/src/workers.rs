//! Cross the worker boundary with Send values. Owner indices and loans are local to a state.
use super::*;
use std::ffi::{CStr, c_void};

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Location {
    site: u32,
    caller: u32,
    contract: bool,
    has_caller: bool,
}
pub(super) type Delivery = Result<Payload, (&'static str, Location)>;

#[unsafe(no_mangle)]
extern "C" fn kf_worker_location_v1(s: &mut State, location: &Location) {
    s.last_location = Some(*location);
}
#[unsafe(no_mangle)]
extern "C" fn kf_take_location_v1(s: &mut State, out: &mut Location) -> bool {
    if let Some(location) = s.last_location.take() {
        *out = location;
        true
    } else {
        false
    }
}

pub(super) enum Payload {
    Cell(u32),
    Text(String),
    Record(Vec<Payload>),
}
impl Payload {
    fn from_item(item: Item) -> Self {
        match item {
            Item::Scalar(n) => Self::Cell(n),
            Item::Owned(owner) => match *owner {
                Owner::Text(s) => Self::Text(s),
                Owner::Record(fields) => {
                    Self::Record(fields.into_iter().map(Self::from_item).collect())
                }
                _ => unreachable!("checker permits only transferable owners"),
            },
        }
    }
    fn into_item(self) -> Item {
        match self {
            Self::Cell(n) => Item::Scalar(n),
            Self::Text(s) => Item::Owned(Box::new(Owner::Text(s))),
            Self::Record(fields) => Item::Owned(Box::new(Owner::Record(
                fields.into_iter().map(Self::into_item).collect(),
            ))),
        }
    }
    fn bytes(&self) -> usize {
        match self {
            Self::Cell(_) => 0,
            Self::Text(s) => s.len(),
            Self::Record(fields) => fields.iter().map(Self::bytes).sum(),
        }
    }
}

// C owns the layout of the output/diagnostic frame. The child supplies its own
// private state, one argument and one result. The function address is immutable code.
type Word = unsafe extern "C" fn(*mut c_void, *const u32, *mut u32, u32) -> i32;
type Run = unsafe extern "C" fn(*mut State, Word, u32, *mut u32) -> *const c_char;

#[unsafe(no_mangle)]
extern "C" fn kf_spawn_v1(
    s: &mut State,
    arg: u32,
    owned: u32,
    result_owned: u32,
    word: Word,
    run: Run,
    spawn_site: u32,
) -> i64 {
    let value = Payload::from_item(s.owners.item(arg, owned));
    let literals = s.literals;
    let meter_text = s.meter_text;
    let result = tasks::transfer(value.bytes()).and_then(|()| {
        tasks::start(move || {
            let mut state = State {
                store: Store::default(),
                saved: None,
                owners: Owners::default(),
                literals,
                error: CString::default(),
                meter_text,
                last_reason: "",
                last_location: None,
            };
            let arg = state.owners.publish(value.into_item());
            let mut answer = 0;
            // The generated caller supplies the checked word and our C trampoline.
            let why = unsafe { run(&mut state, word, arg, &mut answer) };
            if !why.is_null() {
                let reason = if why == state.error.as_ptr() {
                    state.last_reason
                } else {
                    // All other reasons from the trampoline are static C string literals.
                    unsafe { CStr::from_ptr(why) }
                        .to_str()
                        .expect("static diagnostic")
                };
                let mut loc = state
                    .last_location
                    .expect("worker returned a failure location");
                if loc.contract && !loc.has_caller {
                    loc.caller = spawn_site;
                    loc.has_caller = true;
                }
                return Ok(Err((reason, loc)));
            }
            let reply = Payload::from_item(state.owners.item(answer, result_owned));
            tasks::transfer(reply.bytes())?;
            Ok(Ok(reply))
        })
    });
    let result = result.map(|job| s.owners.insert(Owner::Job(job)));
    s.outcome(result)
}
impl State {
    fn delivered(&mut self, value: Delivery) -> ResultOf<Payload> {
        value.map_err(|(reason, location)| {
            self.last_location = Some(location);
            reason
        })
    }
    fn message(&mut self, id: u32, kind: u32) -> ResultOf<channel::Message<'static, Delivery>> {
        if kind == 2 {
            let Owner::Job(job) = self.owners.take(id) else {
                unreachable!()
            };
            Ok(channel::Message::Worker(job))
        } else {
            let payload = Payload::from_item(self.owners.item(id, kind));
            tasks::transfer(payload.bytes())?;
            Ok(channel::Message::Value(Ok(payload)))
        }
    }
    fn send(&mut self, id: u32, value: u32, kind: u32) -> ResultOf<u32> {
        let message = self.message(value, kind)?;
        let Owner::Port(p) = self.owners.get(id) else {
            unreachable!()
        };
        p.send(message)?;
        Ok(id)
    }
    fn recv(&mut self, id: u32) -> ResultOf<u32> {
        let Owner::Port(p) = self.owners.get(id) else {
            unreachable!()
        };
        let delivery = p.recv()?;
        let payload = self.delivered(delivery)?;
        Ok(self.owners.publish(payload.into_item()))
    }
    fn close(&mut self, id: u32, receiver: u32) -> ResultOf<u32> {
        let Owner::Port(p) = self.owners.take(id) else {
            unreachable!()
        };
        p.close_with(receiver != 0, |value| self.delivered(value).map(drop))?;
        Ok(0)
    }
    fn join(&mut self, id: u32, sender: u32) -> ResultOf<u32> {
        if sender != 0 {
            let Owner::Port(p) = self.owners.get(id) else {
                unreachable!()
            };
            p.join()?;
            return Ok(id);
        }
        let Owner::Job(job) = self.owners.take(id) else {
            unreachable!()
        };
        let payload = self.delivered(job.join()?)?;
        Ok(self.owners.publish(payload.into_item()))
    }
}
#[unsafe(no_mangle)]
extern "C" fn kf_channel_v1(s: &mut State, id: u32, kind: u32, receiver: &mut u32) -> i64 {
    let result = s.message(id, kind).map(|message| {
        let (rx, tx) = channel::Port::pair(message);
        *receiver = s.owners.insert(Owner::Port(rx));
        s.owners.insert(Owner::Port(tx))
    });
    s.outcome(result)
}
helper!(kf_send_v1, send, id, value, kind);
helper!(kf_recv_v1, recv, id);
helper!(kf_join_v1, join, id, sender);
helper!(kf_close_v1, close, id, receiver);
