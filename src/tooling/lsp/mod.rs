//! Language Server Protocol over local standard input and output.
mod documents;

use super::{Diagnostic, Report, Snapshot, wire};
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
    Checked(Option<Completed>),
}

struct Completed {
    report: Report,
    tests: Option<Result<(String, Vec<Diagnostic>), String>>,
}

struct Job {
    test: Option<String>,
    snapshot: Snapshot,
    cancelled: Arc<AtomicBool>,
}

impl Job {
    fn execute(self) -> Option<Completed> {
        let report = self
            .snapshot
            .check_until(|| self.cancelled.load(Ordering::Relaxed))?;
        let tests = self.test.as_deref().map(|file| self.run_tests(file));
        Some(Completed { report, tests })
    }

    // Only an explicit command reaches this point. Static analysis already
    // checked the same immutable snapshot, including pins and hidden imports.
    fn run_tests(&self, file: &str) -> Result<(String, Vec<Diagnostic>), String> {
        let snapshot = &self.snapshot;
        let root = &snapshot.0.roots[file];
        if let Some(e) = &snapshot.checked(file, root).error {
            return Err(e.message.clone());
        }
        let libs = root
            .libraries
            .iter()
            .map(|(id, _)| snapshot.text(id).unwrap())
            .collect::<Vec<_>>();
        let project = crate::libraries::assemble_project(snapshot.text(file).unwrap(), &libs)
            .map_err(|e| e.message)?;
        let solutions = crate::synth::Solutions::open(
            &project.source,
            snapshot.text(&super::solution_id(file)),
        )
        .map_err(|e| e.message)?;
        let module = solutions.verify(&project.source).map_err(|e| e.message)?;
        if !module.has_tests() {
            return Err("No tests or laws found".into());
        }
        let report = module.test_snapshot(
            0,
            &Default::default(),
            &Default::default(),
            crate::DEFAULT_SEED,
            || self.cancelled.load(Ordering::Relaxed),
        )?;
        let summary = report.summary();
        let locate = |span: crate::Span| {
            let site = project.locate(&span);
            snapshot.location(root.file(file, site.file), site.span)
        };
        let failures = report
            .failures
            .into_iter()
            .map(|e| Diagnostic {
                root: file.into(),
                primary: locate(e.span),
                message: e.message,
                call: e.call_span.map(locate),
                borrow: None,
                expansion: None,
            })
            .collect();
        Ok((summary, failures))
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
    test: Option<(Value, String)>,
    failures: Vec<Diagnostic>,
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
            (_, "textDocument/codeAction") => {
                let docs = self.docs.as_ref().unwrap();
                let actions = if let Some(uri) = params["textDocument"]["uri"].as_str()
                    && let Some(version) = docs.version(uri)
                    && docs.workspace.0.roots.contains_key(uri)
                {
                    json!([{"title":"Run kforth tests and laws","command":"kforth.test","arguments":[uri,version,docs.workspace.0.revision]}])
                } else {
                    json!([])
                };
                self.result(id, actions);
            }
            (_, "workspace/executeCommand") if params["command"] == "kforth.test" => {
                let docs = self.docs.as_ref().unwrap();
                let args = &params["arguments"];
                let Some(uri) = args[0].as_str() else {
                    return self.error(id, -32602, "Expected test action");
                };
                if !docs.workspace.0.roots.contains_key(uri)
                    || args[1] != json!(docs.version(uri))
                    || args[2] != docs.workspace.0.revision
                {
                    self.error(id, -32801, "Content modified");
                } else if self.test.is_some() || self.requests.iter().any(|(key, ..)| *key == id) {
                    self.error(id, -32602, "Test request already pending");
                } else {
                    self.test = Some((id, uri.to_owned()));
                }
            }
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
            if self
                .test
                .as_ref()
                .is_some_and(|(id, _)| *id == params["id"])
            {
                self.stop_worker();
                self.dirty = !self.docs.as_ref().unwrap().pull;
                let (id, _) = self.test.take().unwrap();
                self.error(id, -32800, "Request cancelled");
                return;
            }
            if let Some(index) = self
                .requests
                .iter()
                .position(|(id, ..)| *id == params["id"])
            {
                let (id, ..) = self.requests.remove(index);
                self.error(id, -32800, "Request cancelled");
                // A push also belongs to the edit that started it.
                if self.test.is_none()
                    && self.requests.is_empty()
                    && self.docs.as_ref().unwrap().pull
                {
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
        self.failures.clear();
        if let Some((id, _)) = self.test.take() {
            self.error(id, code, message);
        }
        for (id, ..) in self.requests.drain(..) {
            self.out.push(failure(id, code, message));
        }
    }

    // At most one worker job is outstanding. Edits arriving during a check
    // coalesce into the next snapshot, even if the old check already finished.
    fn start(&mut self) -> Option<Job> {
        if self.running.is_some()
            || (!self.dirty && self.test.is_none() && self.requests.is_empty())
        {
            return None;
        }
        let snapshot = self.docs.as_ref()?.workspace.snapshot();
        let cancelled = Arc::new(AtomicBool::new(false));
        self.running = Some(cancelled.clone());
        self.dirty = false;
        Some(Job {
            test: self.test.as_ref().map(|(_, uri)| uri.clone()),
            snapshot,
            cancelled,
        })
    }

    fn complete(&mut self, report: Option<Completed>) {
        if self.running.take().unwrap().load(Ordering::Relaxed) {
            return;
        }
        let docs = self.docs.as_mut().unwrap();
        let Some(done) = report else { return };
        let Some(current) = docs.workspace.accept(done.report) else {
            return;
        };
        if let Some(result) = done.tests
            && let Some((id, _)) = self.test.take()
        {
            match result {
                Ok((summary, failures)) => {
                    self.failures = failures;
                    self.out
                        .push(json!({"jsonrpc":"2.0","id":id,"result":{"summary":summary}}));
                }
                Err(message) => self.out.push(failure(id, -32001, &message)),
            }
        }
        let mut groups = docs.collect(current.diagnostics);
        if !self.failures.is_empty() {
            for (uri, issues) in docs.collect(self.failures.clone()) {
                for mut issue in issues {
                    issue["source"] = json!("kforth test");
                    groups.entry(uri.clone()).or_default().push(issue);
                }
            }
        }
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
