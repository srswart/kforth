//! One session per WebAssembly instance. The host writes only to the input buffer.
use kforth::repl::{MAX_INPUT, Session};
use serde_json::json;
use std::cell::RefCell;

#[derive(Default)]
struct Engine {
    session: Session,
    input: Vec<u8>,
    reply: Vec<u8>,
}

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::default();
}

#[unsafe(no_mangle)]
pub extern "C" fn prepare(size: usize) -> *mut u8 {
    ENGINE.with_borrow_mut(|engine| {
        if size > MAX_INPUT {
            return std::ptr::null_mut();
        }
        engine.input.resize(size, 0);
        engine.input.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn evaluate(mode: u32, size: usize) -> *const u8 {
    ENGINE.with_borrow_mut(|engine| {
        let session = &mut engine.session;
        let result = match engine
            .input
            .get(..size)
            .and_then(|s| str::from_utf8(s).ok())
        {
            None => Err("Expected valid UTF-8 input up to 64 KiB".to_string()),
            Some(input) => match mode {
                0 => session.feed(input),
                1 => session.run(input).map(Some),
                _ => Ok(None),
            },
        };
        engine.respond(result)
    })
}

impl Engine {
    fn respond(&mut self, result: Result<Option<String>, String>) -> *const u8 {
        let session = &self.session;
        let error = result.is_err();
        let text = match result {
            Ok(reply) => reply.unwrap_or_default(),
            Err(message) => message,
        };
        let stack = session
            .stack()
            .map(|(ty, value)| {
                json!({
                    "type": ty.to_string(), "value": value
                })
            })
            .collect::<Vec<_>>();
        let words = session.words().map(|word| json!({
            "name": word.name, "effect": word.effect, "detail": word.detail, "user":word.user
        })).collect::<Vec<_>>();
        let reply = json!({
            "text":text, "error":error, "stack":stack, "words":words,
            "continuing":session.continuing(), "version":env!("CARGO_PKG_VERSION")
        });
        self.reply = serde_json::to_vec(&reply).unwrap();
        self.reply.as_ptr()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn reply_size() -> usize {
    ENGINE.with_borrow(|engine| engine.reply.len())
}
