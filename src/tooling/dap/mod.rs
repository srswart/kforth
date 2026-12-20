//! A single, explicitly launched interpreter session on local stdio.
mod inspect;
mod source;

use super::wire;
use crate::{
    debug::{Action, Debugger, Location, Snapshot},
    repl::Session,
};
use inspect::Stop;
use serde_json::{Value, json};
use source::{Bases, Program};
use std::{
    io,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    New,
    Ready,
    Configuring,
    Running,
    Stopped,
    Ended,
    Closed,
}

enum Next {
    Wait,
    Execute,
    Resume(Action),
    Pause,
    Abort,
}

struct Adapter {
    input: mpsc::Receiver<io::Result<Value>>,
    out: io::StdoutLock<'static>,
    seq: u64,
    phase: Phase,
    bases: Option<Bases>,
    program: Option<Program>,
    number: usize,
    last: Option<Location>,
    zed_client: bool,
    next_stop_after: Option<Instant>,
    pause: bool,
    failure: Option<io::Error>,
}

/// The reader can wait on a pipe while the interpreter runs. The interpreter
/// thread alone owns the session, stop lifetimes and outgoing sequence numbers.
pub fn run() -> io::Result<()> {
    let (tx, input) = mpsc::sync_channel(4);
    thread::spawn(move || {
        let mut stdin = io::stdin().lock();
        loop {
            let value = match wire::read(&mut stdin) {
                Ok(Some(bytes)) => serde_json::from_slice(&bytes).map_err(io::Error::other),
                Ok(None) => break,
                Err(e) => Err(e),
            };
            let failed = value.is_err();
            if tx.send(value).is_err() || failed {
                break;
            }
        }
    });
    let mut adapter = Adapter {
        input,
        out: io::stdout().lock(),
        seq: 0,
        phase: Phase::New,
        bases: None,
        program: None,
        number: 0,
        last: None,
        zed_client: false,
        next_stop_after: None,
        pause: false,
        failure: None,
    };
    while adapter.phase != Phase::Closed {
        let Ok(msg) = adapter.input.recv() else { break };
        if let Next::Execute = adapter.request(msg?, None)? {
            adapter.execute()?;
        }
    }
    Ok(())
}

impl Adapter {
    fn send(&mut self, mut msg: Value) -> io::Result<()> {
        self.seq += 1;
        msg["seq"] = json!(self.seq);
        wire::write(&mut self.out, &msg)
    }

    fn event(&mut self, name: &str, body: Value) -> io::Result<()> {
        self.send(json!({"type":"event","event":name,"body":body}))
    }

    fn request(&mut self, msg: Value, state: Option<&Snapshot>) -> io::Result<Next> {
        let command = msg["command"]
            .as_str()
            .ok_or_else(|| io::Error::other("expected DAP command"))?;
        if msg["type"] != "request" || !msg["seq"].is_u64() {
            return Err(io::Error::other("expected DAP request"));
        }
        let mut next = Next::Wait;
        let result = self.dispatch(command, &msg["arguments"], state, &mut next);
        let mut reply = json!({"type":"response","request_seq":msg["seq"],"command":command,"success":result.is_ok()});
        match result {
            Ok(body) => reply["body"] = body,
            Err(message) => {
                reply["message"] = json!(message);
                reply["body"] = json!({});
            }
        }
        let success = reply["success"] == true;
        self.send(reply)?;
        if success && command == "launch" {
            self.event("initialized", json!({}))?;
        }
        if matches!(next, Next::Resume(_)) {
            self.phase = Phase::Running;
            // Zed 1.33 handles the response and the following stop on separate
            // tasks. A late response can clear a new stop. Pace only fast
            // repeat stops in that client, never the interpreter's operations.
            if self.zed_client {
                self.next_stop_after = Some(Instant::now() + Duration::from_millis(25));
            }
        }
        if matches!(next, Next::Abort) && self.phase != Phase::Ended {
            self.phase = Phase::Ended;
            self.event("terminated", json!({}))?;
        }
        if command == "disconnect" {
            self.phase = Phase::Closed;
        }
        Ok(next)
    }

    fn dispatch(
        &mut self,
        command: &str,
        args: &Value,
        state: Option<&Snapshot>,
        next: &mut Next,
    ) -> Result<Value, String> {
        let empty = json!({});
        if command == "disconnect" || command == "terminate" {
            *next = Next::Abort;
            return Ok(empty);
        }
        if command == "initialize" && self.phase == Phase::New {
            self.bases = Some(Bases::new(args)?);
            self.zed_client = args["clientID"] == "zed";
            self.phase = Phase::Ready;
            return Ok(
                json!({"supportsConfigurationDoneRequest":true,"supportsTerminateRequest":true}),
            );
        }
        if command == "launch" && self.phase == Phase::Ready {
            self.program = Some(Program::load(args, self.bases.unwrap())?);
            self.phase = Phase::Configuring;
            return Ok(empty);
        }
        if command == "attach" {
            return Err("only explicit interpreter launch is supported".into());
        }
        if matches!(
            command,
            "evaluate" | "setVariable" | "setExpression" | "writeMemory"
        ) {
            return Err("read-only debugger: evaluation and mutation are disabled".into());
        }
        if self.phase == Phase::Ended {
            if command == "threads" {
                return Ok(json!({"threads":[]}));
            }
            return Err("session ended".into());
        }
        let program = self
            .program
            .as_mut()
            .ok_or("initialize and launch a program first")?;
        if args.get("threadId").is_some_and(|id| id != 1) {
            return Err("unknown thread".into());
        }
        match command {
            "configurationDone" if self.phase == Phase::Configuring => {
                program.unchanged().inspect_err(|_| *next = Next::Abort)?;
                self.phase = Phase::Running;
                *next = Next::Execute;
                Ok(empty)
            }
            "setBreakpoints" => program.replace(args),
            "setExceptionBreakpoints" if args["filters"].as_array().is_some_and(Vec::is_empty) => {
                Ok(json!({"breakpoints":[]}))
            }
            "threads" => Ok(json!({"threads":[{"id":1,"name":"kforth interpreter"}]})),
            "source" => program.content(args),
            "pause" if self.phase == Phase::Running => {
                *next = Next::Pause;
                Ok(empty)
            }
            "stackTrace" | "scopes" | "variables" => {
                let stop = Stop {
                    state: state.ok_or("no active stop")?,
                    number: self.number,
                    program,
                };
                match command {
                    "stackTrace" => stop.stack(args),
                    "scopes" => stop.scopes(args),
                    _ => stop.variables(args),
                }
            }
            "continue" | "next" | "stepIn" | "stepOut" if state.is_some() => {
                program.unchanged().inspect_err(|_| *next = Next::Abort)?;
                *next = Next::Resume(match command {
                    "continue" => Action::Continue,
                    "next" => Action::Over,
                    "stepIn" => Action::Into,
                    _ => Action::Out,
                });
                Ok(if command == "continue" {
                    json!({"allThreadsContinued":true})
                } else {
                    empty
                })
            }
            _ => Err(format!(
                "unsupported request or invalid session state: {command}"
            )),
        }
    }

    fn execute(&mut self) -> io::Result<()> {
        let mut session = Session::default();
        let source = self.program.as_ref().unwrap().text.clone();
        let result = session.debug_run(&source, self);
        if let Some(e) = self.failure.take() {
            return Err(e);
        }
        if self.phase != Phase::Running {
            return Ok(());
        }
        let program = self.program.as_ref().unwrap();
        let result = program.unchanged().and(result);
        let code = match result {
            Ok(stack) => {
                let text = session.take_output();
                if !text.is_empty() {
                    self.event("output", json!({"category":"stdout","output":text}))?;
                }
                self.event(
                    "output",
                    json!({"category":"console","output":format!("{stack}\n")}),
                )?;
                0
            }
            Err(reason) => {
                let mut body = self
                    .last
                    .as_ref()
                    .map_or_else(|| json!({}), |at| program.position(at));
                body["category"] = json!("stderr");
                body["output"] = json!(format!("{reason}\n"));
                self.event("output", body)?;
                1
            }
        };
        self.phase = Phase::Ended;
        self.event("exited", json!({"exitCode":code}))?;
        self.event("terminated", json!({}))
    }

    fn inspect(&mut self, s: &Snapshot) -> io::Result<Action> {
        if self.phase != Phase::Running {
            return Ok(Action::Abort);
        }
        let at = &s.active().at;
        self.last = Some(at.clone());
        let program = self.program.as_ref().unwrap();
        let hit = program.hit(at);
        let reason = if hit.is_some() {
            "breakpoint"
        } else if self.pause {
            "pause"
        } else if self.number == 0 {
            if !program.stop_on_entry {
                return Ok(Action::Continue);
            }
            "entry"
        } else {
            "step"
        };
        if let Some(delay) = self
            .next_stop_after
            .take()
            .and_then(|t| t.checked_duration_since(Instant::now()))
        {
            thread::sleep(delay);
        }
        if program.unchanged().is_err() {
            return Ok(Action::Abort);
        }
        self.pause = false;
        self.phase = Phase::Stopped;
        self.number += 1;
        let mut body = json!({"reason":reason,"threadId":1,"allThreadsStopped":true});
        if let Some(id) = hit {
            body["hitBreakpointIds"] = json!([id]);
        }
        self.event("stopped", body)?;
        while let Ok(msg) = self.input.recv() {
            match self.request(msg?, Some(s))? {
                Next::Resume(action) => return Ok(action),
                Next::Abort => return Ok(Action::Abort),
                _ => {}
            }
        }
        // EOF while paused must discard all pending writes and output.
        self.phase = Phase::Closed;
        Ok(Action::Abort)
    }
}

impl Debugger for Adapter {
    fn pause_requested(&mut self, at: &Location) -> bool {
        self.last = Some(at.clone());
        match self.input.try_recv() {
            Ok(msg) => match msg.and_then(|msg| self.request(msg, None)) {
                Ok(Next::Pause) => self.pause = true,
                Ok(Next::Abort) => return true,
                Err(e) => {
                    self.failure = Some(e);
                    self.phase = Phase::Closed;
                    return true;
                }
                _ => {}
            },
            Err(mpsc::TryRecvError::Disconnected) => {
                self.phase = Phase::Closed;
                return true;
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
        self.pause || self.program.as_ref().unwrap().hit(at).is_some()
    }
    fn stopped(&mut self, s: &Snapshot) -> Action {
        self.inspect(s).unwrap_or_else(|e| {
            self.failure = Some(e);
            Action::Abort
        })
    }
}
