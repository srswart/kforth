//! A real client on two pipes, with no Cargo, editor or kforth on the adapter PATH.
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

struct Client {
    child: Child,
    inbox: Receiver<Value>,
    seq: u32,
    received: u32,
}
impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Client {
    fn new(zero_based: bool) -> Self {
        Self::for_client(zero_based, "test")
    }

    fn for_client(zero_based: bool, client: &str) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_kforth"))
            .args(["dap", "--stdio"])
            .env("PATH", "")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stream = BufReader::new(child.stdout.take().unwrap());
        let (tx, inbox) = mpsc::channel();
        thread::spawn(move || {
            let mut header = String::new();
            while stream.read_line(&mut header).unwrap() > 0 {
                let size = header
                    .strip_prefix("Content-Length: ")
                    .unwrap()
                    .trim()
                    .parse::<usize>()
                    .unwrap();
                header.clear();
                assert_eq!(stream.read_line(&mut header).unwrap(), 2);
                header.clear();
                let mut bytes = vec![0; size];
                stream.read_exact(&mut bytes).unwrap();
                tx.send(serde_json::from_slice(&bytes).unwrap()).unwrap();
            }
        });
        let mut c = Self {
            child,
            inbox,
            seq: 0,
            received: 0,
        };
        let caps = c.ok(
            "initialize",
            json!({
                "clientID":client, "adapterID":"kforth", "linesStartAt1":!zero_based,
                "columnsStartAt1":!zero_based, "pathFormat":"path"
            }),
        );
        assert_eq!(caps["supportsConfigurationDoneRequest"], true);
        assert_ne!(caps["supportsSetVariable"], true);
        c
    }
    fn send(&mut self, command: &str, args: Value) {
        self.seq += 1;
        let data =
            json!({"type":"request","seq":self.seq,"command":command,"arguments":args}).to_string();
        let input = self.child.stdin.as_mut().unwrap();
        write!(input, "Content-Length: {}\r\n\r\n{}", data.len(), data).unwrap();
        input.flush().unwrap();
    }
    fn read(&mut self) -> Value {
        let reply = self
            .inbox
            .recv_timeout(Duration::from_secs(5))
            .expect("adapter reply");
        self.received += 1;
        assert_eq!(reply["seq"], self.received, "{reply}");
        reply
    }
    fn response(&mut self, command: &str, args: Value, ok: bool) -> Value {
        self.send(command, args);
        let msg = self.read();
        assert_eq!(msg["type"], "response", "{msg}");
        assert_eq!(msg["request_seq"], self.seq);
        assert_eq!(msg["command"], command);
        assert_eq!(msg["success"], ok, "{msg}");
        if ok {
            msg["body"].clone()
        } else {
            assert!(msg["body"].is_object(), "{msg}");
            msg["message"].clone()
        }
    }
    fn ok(&mut self, cmd: &str, args: Value) -> Value {
        self.response(cmd, args, true)
    }
    fn fail(&mut self, cmd: &str, args: Value) -> String {
        self.response(cmd, args, false).as_str().unwrap().to_owned()
    }
    fn event(&mut self, name: &str) -> Value {
        let msg = self.read();
        assert_eq!(msg["type"], "event", "{msg}");
        assert_eq!(msg["event"], name, "{msg}");
        msg["body"].clone()
    }
    fn launch(&mut self, args: Value) {
        self.ok("launch", args);
        self.event("initialized");
    }
    fn breaks(&mut self, path: &Path, points: Value) -> Value {
        self.ok(
            "setBreakpoints",
            json!({"source":{"path":path},"breakpoints":points}),
        )["breakpoints"]
            .clone()
    }
    fn stack(&mut self) -> Value {
        self.ok("stackTrace", json!({"threadId":1}))["stackFrames"].clone()
    }
    fn scope(&mut self, frame: &Value, name: &str) -> Value {
        let body = self.ok("scopes", json!({"frameId":frame["id"]}));
        body["scopes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["name"] == name)
            .unwrap()["variablesReference"]
            .clone()
    }
    fn vars(&mut self, id: &Value) -> Value {
        self.ok("variables", json!({"variablesReference":id}))["variables"].clone()
    }
    fn step(&mut self, op: &str) {
        self.ok(op, json!({"threadId":1}));
    }
    fn ended(&mut self, code: i32) {
        assert_eq!(self.event("exited")["exitCode"], code);
        self.event("terminated");
        assert_eq!(self.ok("threads", json!({}))["threads"], json!([]));
        self.ok("disconnect", json!({}));
        self.closed();
    }
    fn closed(&mut self) {
        assert!(matches!(
            self.inbox.recv_timeout(Duration::from_secs(5)),
            Err(mpsc::RecvTimeoutError::Disconnected)
        ));
        assert!(self.child.wait().unwrap().success());
    }
}

fn fixture(name: &str, text: &str) -> PathBuf {
    let file = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("dap {}-{name}.kf", std::process::id()));
    fs::write(&file, text).unwrap();
    file
}

#[test]
fn guard_visits_each_call_and_invalidates_handles_at_resume() {
    let path = fs::canonicalize("examples/guard.kf").unwrap();
    let mut c = Client::new(false);
    c.launch(json!({"program":path}));
    let points = c.breaks(&path, json!([{"line":1},{"line":3}]));
    assert_eq!(points[0]["verified"], false);
    assert_eq!(points[1]["verified"], true);
    assert_eq!(points[1]["column"], 5);
    c.ok("configurationDone", json!({}));
    let mut previous = None;
    for arg in ["0", "4", "-5"] {
        let stop = c.event("stopped");
        assert_eq!(stop["reason"], "breakpoint");
        assert_eq!(stop["hitBreakpointIds"][0], points[1]["id"]);
        assert_eq!(c.ok("threads", json!({}))["threads"][0]["id"], 1);
        let frames = c.stack();
        assert_eq!(frames[0]["name"], "share");
        assert_eq!(frames[0]["line"], 3);
        assert_eq!(frames[1]["name"], "main");
        let id = c.scope(&frames[0], "Data stack");
        assert_eq!(c.vars(&id)[0]["value"], arg);
        if let Some((old_frame, old_id)) = previous.take() {
            c.fail("variables", json!({"variablesReference":old_id}));
            c.fail("scopes", json!({"frameId":old_frame}));
        }
        previous = Some((frames[0]["id"].clone(), id));
        if arg == "0" {
            c.step("stepOut");
            assert_eq!(c.event("stopped")["reason"], "step");
            let f = c.stack();
            assert_eq!(f[0]["name"], "main");
            let data = c.scope(&f[0], "Data stack");
            assert_eq!(c.vars(&data)[0]["value"], "0");
        }
        c.step("continue");
    }
    assert_eq!(c.event("output")["output"], "[ 5 ]\n");
    c.ended(0);
}

#[test]
fn inspect_saved_values_and_tentative_state_then_disconnect() {
    let path = fixture(
        "abort",
        "3 variable score 9 score ! 65 emit 4 >r \"é\" string & len nip r> +",
    );
    let mut c = Client::new(true);
    c.launch(json!({"program":path}));
    let points = c.breaks(&path, json!([{"line":0,"column":53}]));
    assert_eq!(points[0]["verified"], true);
    c.ok("configurationDone", json!({}));
    c.event("stopped");
    let f = c.stack();
    assert_eq!(f[0]["line"], 0);
    let data = c.scope(&f[0], "Data stack");
    let rows = c.vars(&data);
    assert!(rows[0]["value"].as_str().unwrap().contains("slot"));
    let saved = c.scope(&f[0], "Return stack");
    assert_eq!(c.vars(&saved)[0]["value"], "4");
    let storage = c.scope(&f[0], "Tentative storage");
    assert_eq!(c.vars(&storage)[0]["value"], "9");
    c.fail("evaluate", json!({"expression":"100 score !"}));
    c.fail(
        "setVariable",
        json!({"variablesReference":data,"name":"0","value":"0"}),
    );
    c.ok("disconnect", json!({}));
    c.event("terminated");
    c.closed();
}

#[test]
fn failed_launch_changed_source_and_trap_do_not_publish_a_candidate() {
    let mut c = Client::new(false);
    let path = fixture("trap", "65 emit 1 0 /");
    for backend in ["native", "wasm", "wasm-direct", "wasi"] {
        assert!(
            c.fail("launch", json!({"program":path,"target":backend}))
                .contains("interpreter")
        );
    }
    c.fail("attach", json!({}));
    c.launch(json!({"program":path}));
    c.ok("configurationDone", json!({}));
    let trap = c.event("output");
    assert_eq!(trap["category"], "stderr");
    assert!(
        trap["output"]
            .as_str()
            .unwrap()
            .contains("division by zero")
    );
    assert_eq!(trap["line"], 1);
    assert_eq!(trap["column"], 13);
    c.ended(1);

    let mut c = Client::new(false);
    c.launch(json!({"program":path,"stopOnEntry":true}));
    c.ok("configurationDone", json!({}));
    assert_eq!(c.event("stopped")["reason"], "entry");
    fs::write(&path, "65 emit 1 1 /").unwrap();
    assert_eq!(c.breaks(&path, json!([{"line":1}]))[0]["verified"], false);
    assert!(
        c.fail("continue", json!({"threadId":1}))
            .contains("changed")
    );
    c.event("terminated");
    c.ok("disconnect", json!({}));
    c.closed();
}

#[test]
fn explicit_attachments_follow_link_order_and_selected_branch() {
    let root = fs::canonicalize("examples/library").unwrap();
    let path = root.join("triple.kf");
    let mut c = Client::new(false);
    c.launch(
        json!({"cwd":root,"program":"combined.kf","libraries":["triple.kf","base.kf","double.kf"]}),
    );
    assert_eq!(c.breaks(&path, json!([{"line":5}]))[0]["verified"], true);
    c.ok("configurationDone", json!({}));
    c.event("stopped");
    let frames = c.stack();
    assert_eq!(frames[0]["name"], "Triple::scale");
    assert_eq!(frames[0]["source"]["path"], path.to_str().unwrap());
    assert_eq!(frames[1]["line"], 7);
    c.step("next");
    c.event("stopped");
    assert_eq!(c.stack()[0]["name"], "Triple::scale");
    c.step("stepIn");
    c.event("stopped");
    assert_eq!(c.stack()[0]["name"], "Base::apply");
    c.step("continue");
    assert_eq!(c.event("output")["output"], "[ 20 ]\n");
    c.ended(0);
}

#[test]
fn clearing_breakpoints_and_stepping_over_a_call_on_the_same_line() {
    let path = fs::canonicalize("examples/guard.kf").unwrap();
    let mut c = Client::new(false);
    c.launch(json!({"program":path,"stopOnEntry":true}));
    let points = c.breaks(&path, json!([{"line":3},{"line":6,"condition":"1"}]));
    assert_eq!(points[0]["verified"], true);
    assert_eq!(points[1]["verified"], false);
    let cleared = c.ok("setBreakpoints", json!({"source":{"path":path}}));
    assert_eq!(cleared["breakpoints"], json!([]));
    c.ok("configurationDone", json!({}));
    assert_eq!(c.event("stopped")["reason"], "entry");
    c.step("next");
    c.event("stopped");
    assert_eq!(c.stack()[0]["column"], 7);
    c.step("next");
    assert_eq!(c.event("stopped")["reason"], "step");
    let f = c.stack();
    assert_eq!(f[0]["column"], 13);
    let data = c.scope(&f[0], "Data stack");
    assert_eq!(c.vars(&data)[0]["value"], "0");
    c.fail("variables", json!({"variablesReference":f[0]["id"]}));
    c.fail("scopes", json!({"frameId":data}));
    c.step("continue");
    assert_eq!(c.event("output")["output"], "[ 5 ]\n");
    c.ended(0);
}

#[test]
fn pause_a_running_loop_and_terminate_without_publishing() {
    let mut c = Client::new(false);
    let path = fixture("loop", "65 emit BEGIN 0 UNTIL");
    c.launch(json!({"program":path}));
    c.send("configurationDone", json!({}));
    c.send("pause", json!({"threadId":1}));
    for command in ["configurationDone", "pause"] {
        let msg = c.read();
        assert_eq!(msg["command"], command, "{msg}");
        assert_eq!(msg["success"], true);
    }
    assert_eq!(c.event("stopped")["reason"], "pause");
    c.ok("terminate", json!({}));
    c.event("terminated");
    c.ok("disconnect", json!({}));
    c.closed();
}

#[test]
fn first_site_can_break_and_step_into_embedded_source() {
    let mut c = Client::new(false);
    let path = fixture("space", "space");
    c.launch(json!({"program":path}));
    c.breaks(&path, json!([{"line":1}]));
    c.ok("configurationDone", json!({}));
    assert_eq!(c.event("stopped")["reason"], "breakpoint");
    c.step("stepIn");
    c.event("stopped");
    let frames = c.ok(
        "stackTrace",
        json!({"threadId":1,"startFrame":0,"levels":1}),
    );
    assert_eq!(frames["stackFrames"].as_array().unwrap().len(), 1);
    assert_eq!(frames["stackFrames"][0]["source"]["sourceReference"], 1);
    let text = c.ok("source", json!({"sourceReference":1}));
    assert!(text["content"].as_str().unwrap().contains("32 emit"));
    c.fail(
        "source",
        json!({"sourceReference":0,"source":{"path":"not-in-launch.kf"}}),
    );
    c.step("continue");
    assert_eq!(c.event("output")["output"], " ");
    assert_eq!(c.event("output")["category"], "console");
    c.ended(0);
}

#[test]
fn changed_dependency_aborts_even_when_the_entry_file_is_untouched() {
    let mut c = Client::new(false);
    let path = fixture("consumer", "1 +");
    c.fail("launch", json!({"program":path}));
    let original = fs::read_to_string("examples/library/base.kf").unwrap();
    let library = fixture("base", &original);
    fs::write(&path, "1 2 +").unwrap();
    c.launch(json!({"program":path,"libraries":[library],"stopOnEntry":true}));
    c.ok("configurationDone", json!({}));
    c.event("stopped");
    fs::write(&library, format!("{original}\n")).unwrap();
    let pinned = c.ok(
        "source",
        json!({"sourceReference":0,"source":{"path":library}}),
    );
    assert_eq!(pinned["content"], original);
    assert!(c.fail("stepIn", json!({"threadId":1})).contains("changed"));
    c.event("terminated");
    c.ok("disconnect", json!({}));
    c.closed();
}

#[test]
fn zed_loan_walkthrough_steps_from_the_borrow_to_the_byte_count() {
    let mut c = Client::for_client(false, "zed");
    let path = fs::canonicalize("examples/zed/loan.kf").unwrap();
    c.launch(json!({"program":path,"stopOnEntry":true}));
    assert_eq!(c.breaks(&path, json!([{"line":5}]))[0]["verified"], true);
    c.ok("configurationDone", json!({}));
    assert_eq!(c.event("stopped")["reason"], "entry");
    for (command, reason, ty) in [
        ("continue", "breakpoint", "&String"),
        ("next", "step", "i32"),
    ] {
        c.step(command);
        assert_eq!(c.event("stopped")["reason"], reason);
        let frame = &c.stack()[0];
        assert_eq!(frame["line"], 5);
        let data = c.scope(frame, "Data stack");
        let items = c.vars(&data);
        assert_eq!(items[0]["type"], ty);
        if command == "next" {
            assert_eq!(items[0]["value"], "5");
        }
        let saved = c.scope(frame, "Return stack");
        assert_eq!(c.vars(&saved)[0]["value"], "4");
    }
    c.step("continue");
    assert_eq!(c.event("output")["output"], "[ 9 ]\n");
    c.ended(0);
}
