//! One session per WebAssembly instance. The host writes only to the input buffer.
mod compiler;

use kforth::bindings::ui::{Controls, Event, GRID, Handler};
use kforth::repl::{MAX_INPUT, Session};
#[cfg(target_arch = "wasm32")]
use serde_json::Value as Json;
use serde_json::json;
use std::cell::RefCell;

#[derive(Default)]
struct Engine {
    session: Session,
    input: Vec<u8>,
    reply: Vec<u8>,
    upload: Option<Result<Upload, &'static str>>,
}

struct Upload {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::default();
}

#[unsafe(no_mangle)]
pub extern "C" fn prepare(size: usize) -> *mut u8 {
    ENGINE.with_borrow_mut(|engine| {
        // Escaping a UTF-8 byte can take up to six JSON bytes. The session
        // checks the decoded source limit before parsing a project.
        if size > 6 * MAX_INPUT + 16 {
            return std::ptr::null_mut();
        }
        engine.input.resize(size, 0);
        engine.input.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn prepare_task(size: usize) -> *mut u8 {
    if size > 8 << 20 {
        return std::ptr::null_mut();
    }
    ENGINE.with_borrow_mut(|engine| {
        engine.input.resize(size, 0);
        engine.input.as_mut_ptr()
    })
}

// Refresh before every attempt, including worker retries. The host only
// supplies availability bits. DOM identities never enter Wasm memory.
#[unsafe(no_mangle)]
pub extern "C" fn controls(button: bool, label: bool, canvas: bool) {
    ENGINE.with_borrow_mut(|engine| {
        engine.session.set_controls(Controls {
            button,
            label,
            canvas,
        })
    });
}

fn apply(session: &mut Session, mode: u32, input: &str) -> Result<Option<String>, String> {
    match mode {
        0 => session.feed(input),
        1 => session.run(input).map(Some),
        3 => serde_json::from_str::<(String, Vec<String>)>(input)
            .map_err(|_| "Expected editor text and a list of library sources".to_string())
            .and_then(|(root, libs)| {
                let files = libs.iter().map(String::as_str).collect::<Vec<_>>();
                session.run_with_libraries(&root, &files)
            })
            .map(Some),
        6 => match input {
            "click" => session.deliver(Event::Click).map(Some),
            _ => serde_json::from_str::<[i32; 2]>(input)
                .map_err(|_| "invalid UI event".to_string())
                .and_then(|[x, y]| session.deliver(Event::Point(x, y)))
                .map(Some),
        },
        _ => Ok(None),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn evaluate(mode: u32, size: usize) -> *const u8 {
    ENGINE.with_borrow_mut(|engine| {
        let Some(input) = engine
            .input
            .get(..size)
            .and_then(|s| str::from_utf8(s).ok())
        else {
            return engine.respond(Err("Expected valid UTF-8 input up to 64 KiB".into()));
        };
        #[cfg(target_arch = "wasm32")]
        if mode == 5 {
            let response = kforth::remote::execute(input);
            return engine.json(&response.unwrap_or(Json::Null));
        }
        #[cfg(not(target_arch = "wasm32"))]
        let result = apply(&mut engine.session, mode, input);
        #[cfg(target_arch = "wasm32")]
        let result = if mode == 4 {
            let Ok((op, source, ready)) = serde_json::from_str::<(u32, String, Vec<Json>)>(input)
            else {
                return engine.respond(Err("invalid task request".into()));
            };
            let mut candidate = engine.session.clone();
            match kforth::remote::attempt(ready, || apply(&mut candidate, op, &source)) {
                Err(request) => return engine.json(&request),
                Ok(result) => {
                    engine.session = candidate;
                    result
                }
            }
        } else {
            apply(&mut engine.session, mode, input)
        };
        engine.respond(result)
    })
}

impl Engine {
    #[cfg(target_arch = "wasm32")]
    fn json(&mut self, value: &Json) -> *const u8 {
        self.reply = serde_json::to_vec(value).unwrap();
        self.reply.as_ptr()
    }
    fn respond(&mut self, result: Result<Option<String>, String>) -> *const u8 {
        let output = self.session.take_output();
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
            "name": word.name, "kind":word.kind, "effect": word.effect, "detail": word.detail, "user":word.user, "library":word.library
        })).collect::<Vec<_>>();
        let storage = session
            .storage()
            .into_iter()
            .map(|row| {
                json!({
                    "name": row.name, "type": row.kind, "value": row.value,
                    "length": row.length, "preview": row.preview
                })
            })
            .collect::<Vec<_>>();
        let view = session.view();
        let reply = json!({
            "ui": {
                "button": view.button, "label": view.label, "click": view.listens(Handler::Click),
                "grid": GRID, "marker": view.marker, "point": view.listens(Handler::Point)
            },
            "storage": storage,
            "text":text, "output":output, "error":error, "stack":stack, "words":words,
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

// The host writes the validated buffer synchronously, then calls push_image
// to consume either the pixels or the validation error.
#[unsafe(no_mangle)]
pub extern "C" fn prepare_image(width: usize, height: usize, size: usize) -> *mut u8 {
    ENGINE.with_borrow_mut(|engine| {
        let checked = engine.session.check_image(width, height, size);
        let upload = engine.upload.insert(checked.map(|()| Upload {
            width,
            height,
            rgba: vec![0; size],
        }));
        match upload {
            Ok(upload) => upload.rgba.as_mut_ptr(),
            Err(_) => std::ptr::null_mut(),
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn push_image() -> *const u8 {
    ENGINE.with_borrow_mut(|engine| {
        let result = match engine.upload.take().unwrap_or(Err("missing image input")) {
            Ok(Upload {
                width,
                height,
                rgba,
            }) => engine.session.push_image(width, height, rgba).map(Some),
            Err(err) => Err(err.to_string()),
        };
        engine.respond(result)
    })
}

// These getters never allocate. The next session change may release the image.
#[unsafe(no_mangle)]
pub extern "C" fn preview_ptr() -> *const u8 {
    ENGINE.with_borrow(|e| {
        e.session
            .preview()
            .map_or(std::ptr::null(), |img| img.pixels().as_ptr())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn preview_width() -> i32 {
    ENGINE.with_borrow(|e| e.session.preview().map_or(0, |img| img.width()))
}

#[unsafe(no_mangle)]
pub extern "C" fn preview_height() -> i32 {
    ENGINE.with_borrow(|e| e.session.preview().map_or(0, |img| img.height()))
}
