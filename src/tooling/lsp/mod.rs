//! Language Server Protocol over local standard input and output.
mod documents;
mod wire;

use super::{Report, Snapshot};
use documents::{Documents, Query, Update};
use serde_json::{Value, json};
use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

enum Event {
    Frame(io::Result<Option<Vec<u8>>>),
    Checked(Option<Report>),
}

struct Job {
    snapshot: Snapshot,
    cancelled: Arc<AtomicBool>,
}

impl Job {
    fn execute(self) -> Option<Report> {
        self.snapshot
            .check_until(|| self.cancelled.load(Ordering::Relaxed))
    }
}

/// Serve one editor connection. Only the event loop writes to stdout.
/// A blocked reader and a compiler checking an old revision cannot block each other.
pub fn run() -> io::Result<()> {
    let (events, inbox) = mpsc::sync_channel(8);
    let reader = events.clone();
    thread::spawn(move || {
        let mut input = io::stdin().lock();
        loop {
            let frame = wire::read(&mut input);
            let end = !matches!(frame, Ok(Some(_)));
            if reader.send(Event::Frame(frame)).is_err() || end {
                break;
            }
        }
    });
    let (worker, jobs) = mpsc::channel::<Job>();
    thread::Builder::new().stack_size(8 << 20).spawn(move || {
        for job in jobs {
            if events.send(Event::Checked(job.execute())).is_err() {
                break;
            }
        }
    })?;
    let mut server = Server::default();
    let mut out = io::stdout().lock();
    for event in inbox {
        match event {
            Event::Frame(frame) => {
                let Some(bytes) = frame? else { break };
                match serde_json::from_slice(&bytes) {
                    Ok(message) => {
                        if server.dispatch(message) {
                            break;
                        }
                    }
                    Err(_) => server.error(Value::Null, -32700, "Parse error"),
                }
            }
            Event::Checked(report) => server.complete(report),
        }
        for msg in server.out.drain(..) {
            wire::write(&mut out, &msg)?;
        }
        if let Some(job) = server.start() {
            worker
                .send(job)
                .map_err(|_| io::Error::other("compiler worker stopped"))?;
        }
    }
    if server.phase == Phase::Shutdown {
        Ok(())
    } else {
        Err(io::Error::other("language server exited before shutdown"))
    }
}

#[derive(Default, PartialEq)]
enum Phase {
    #[default]
    New,
    Starting,
    Ready,
    Shutdown,
}

#[derive(Default)]
struct Server {
    phase: Phase,
    docs: Option<Documents>,
    running: Option<Arc<AtomicBool>>,
    dirty: bool,
    requests: Vec<(Value, String, Query)>,
    out: Vec<Value>,
}

fn failure(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

impl Server {
    fn error(&mut self, id: Value, code: i32, message: &str) {
        self.out.push(failure(id, code, message));
    }

    fn result(&mut self, id: Value, result: Value) {
        self.out
            .push(json!({"jsonrpc":"2.0","id":id,"result":result}));
    }

    // True ends this connection. Notifications never receive request replies.
    fn dispatch(&mut self, msg: Value) -> bool {
        let id = msg.get("id");
        let method = msg["method"].as_str();
        if msg["jsonrpc"] != "2.0"
            || method.is_none()
            || id.is_some_and(|id| !id.is_string() && !id.is_i64())
        {
            self.error(Value::Null, -32600, "Invalid Request");
            return false;
        }
        let method = method.unwrap();
        let params = &msg["params"];
        if let Some(id) = id {
            self.request(id.clone(), method, params);
        } else if method == "exit" {
            return true;
        } else if method == "initialized" && self.phase == Phase::Starting {
            self.phase = Phase::Ready;
        } else if self.phase == Phase::Ready {
            self.notify(method, params);
        }
        false
    }

    fn request(&mut self, id: Value, method: &str, params: &Value) {
        match (&self.phase, method) {
            (Phase::New, "initialize") => {
                if let Some((docs, result)) = Documents::initialize(params) {
                    self.docs = Some(docs);
                    self.phase = Phase::Starting;
                    self.result(id, result);
                } else {
                    self.error(id, -32602, "Invalid initialize parameters");
                }
            }
            (Phase::New, _) => self.error(id, -32002, "Server not initialized"),
            (Phase::Shutdown, _) | (_, "initialize") => self.error(id, -32600, "Invalid Request"),
            (_, "shutdown") => {
                self.invalidate(-32800, "Request cancelled");
                self.phase = Phase::Shutdown;
                self.result(id, Value::Null);
            }
            (Phase::Starting, _) => self.error(id, -32002, "Waiting for initialized"),
            (_, "textDocument/diagnostic") if !self.docs.as_ref().unwrap().pull => {
                self.error(id, -32601, "Method not found")
            }
            (
                _,
                "textDocument/diagnostic"
                | "textDocument/hover"
                | "textDocument/definition"
                | "textDocument/completion",
            ) => {
                let docs = self.docs.as_ref().unwrap();
                if let Some(uri) = params["textDocument"]["uri"].as_str()
                    && let Some(query) = docs.query(method, uri, params)
                    && !self.requests.iter().any(|(key, ..)| *key == id)
                {
                    self.requests.push((id, uri.to_owned(), query));
                } else {
                    self.error(
                        id,
                        -32602,
                        "Expected an open document, valid parameters and a unique request ID",
                    );
                }
            }
            _ => self.error(id, -32601, "Method not found"),
        }
    }

    fn notify(&mut self, method: &str, params: &Value) {
        if method == "$/cancelRequest" {
            if let Some(index) = self
                .requests
                .iter()
                .position(|(id, ..)| *id == params["id"])
            {
                let (id, ..) = self.requests.remove(index);
                self.error(id, -32800, "Request cancelled");
                // A push also belongs to the edit that started it.
                if self.requests.is_empty() && self.docs.as_ref().unwrap().pull {
                    self.stop_worker();
                }
            }
            return;
        }
        let Some(update) = self.docs.as_mut().unwrap().update(method, params) else {
            return;
        };
        self.invalidate(-32801, "Content modified");
        let docs = self.docs.as_mut().unwrap();
        self.dirty = !docs.pull;
        if let Update::Closed(uri, version) | Update::NeedFull(uri, version) = &update
            && !docs.pull
        {
            docs.publish(uri, *version, Vec::new(), &mut self.out);
        }
        if let Update::NeedFull(uri, _) = update {
            self.out.push(json!({"jsonrpc":"2.0","method":"window/logMessage",
                "params":{"type":2,"message":format!("Invalid edit for {uri}. Send a full replacement or reopen the document.")}}));
        }
    }

    fn stop_worker(&self) {
        if let Some(cancelled) = &self.running {
            cancelled.store(true, Ordering::Relaxed);
        }
    }

    fn invalidate(&mut self, code: i32, message: &str) {
        self.stop_worker();
        self.dirty = false;
        for (id, ..) in self.requests.drain(..) {
            self.out.push(failure(id, code, message));
        }
    }

    // At most one worker job is outstanding. Edits arriving during a check
    // coalesce into the next snapshot, even if the old check already finished.
    fn start(&mut self) -> Option<Job> {
        if self.running.is_some() || (!self.dirty && self.requests.is_empty()) {
            return None;
        }
        let snapshot = self.docs.as_ref()?.workspace.snapshot();
        let cancelled = Arc::new(AtomicBool::new(false));
        self.running = Some(cancelled.clone());
        self.dirty = false;
        Some(Job {
            snapshot,
            cancelled,
        })
    }

    fn complete(&mut self, report: Option<Report>) {
        if self.running.take().unwrap().load(Ordering::Relaxed) {
            return;
        }
        let docs = self.docs.as_mut().unwrap();
        let Some(current) = report.and_then(|r| docs.workspace.accept(r)) else {
            return;
        };
        let groups = docs.collect(current.diagnostics);
        let snapshot = docs.workspace.snapshot();
        for (id, uri, query) in self.requests.drain(..) {
            let items = groups.get(&uri).map(Vec::as_slice).unwrap_or_default();
            let result = query.reply(&snapshot, &uri, items);
            self.out
                .push(json!({"jsonrpc":"2.0","id":id,"result":result}));
        }
        if !docs.pull {
            for (uri, items) in groups {
                docs.publish(&uri, docs.version(&uri).unwrap(), items, &mut self.out);
            }
        }
    }
}

#[cfg(test)]
mod tests;
