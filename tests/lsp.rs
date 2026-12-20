use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

const FILE: &str = "file:///loan.kf";
const LIB: &str = "file:///lib.kf";
const LOAN: &str = include_str!("fixtures/loan-error.kf");

struct Client {
    child: Child,
    replies: Receiver<Value>,
}

impl Client {
    fn new() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_kforth"))
            .arg("lsp")
            .env("PATH", "")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = BufReader::new(child.stdout.take().unwrap());
        let (tx, replies) = mpsc::channel();
        thread::spawn(move || {
            let mut header = String::new();
            while input.read_line(&mut header).unwrap() > 0 {
                let Some(len) = header
                    .strip_prefix("Content-Length: ")
                    .and_then(|h| h.trim().parse().ok())
                else {
                    tx.send(json!({"stray":header})).unwrap();
                    break;
                };
                header.clear();
                input.read_line(&mut header).unwrap();
                assert_eq!(header, "\r\n");
                header.clear();
                let mut body = vec![0; len];
                input.read_exact(&mut body).unwrap();
                if tx.send(serde_json::from_slice(&body).unwrap()).is_err() {
                    break;
                }
            }
        });
        Self { child, replies }
    }

    fn frame(&mut self, text: &str) {
        let out = self.child.stdin.as_mut().unwrap();
        write!(out, "Content-Length: {}\r\n\r\n{text}", text.len()).unwrap();
        out.flush().unwrap();
    }

    fn send(&mut self, msg: Value) {
        self.frame(&msg.to_string())
    }

    fn receive(&self) -> Value {
        let msg = self
            .replies
            .recv_timeout(Duration::from_secs(5))
            .expect("waiting for framed reply");
        assert_eq!(msg["jsonrpc"], "2.0", "{msg}");
        msg
    }

    fn init(&mut self, capabilities: Value, options: Value) -> Value {
        self.send(
            json!({"jsonrpc":"2.0","id":"start","method":"initialize","params":{
            "capabilities":capabilities,"initializationOptions":options}}),
        );
        let reply = self.receive();
        assert_eq!(reply["id"], "start");
        self.send(json!({"jsonrpc":"2.0","method":"initialized","params":{}}));
        reply["result"]["capabilities"].clone()
    }

    fn notify(&mut self, method: &str, params: Value) {
        self.send(json!({"jsonrpc":"2.0","method":method,"params":params}));
    }

    fn open(&mut self, uri: &str, text: &str) {
        self.notify(
            "textDocument/didOpen",
            json!({"textDocument":{"uri":uri,"version":1,"text":text,"languageId":"kforth"}}),
        );
    }

    fn change(&mut self, uri: &str, version: i32, edits: Value) {
        self.notify(
            "textDocument/didChange",
            json!({"textDocument":{"uri":uri,"version":version},"contentChanges":edits}),
        );
    }

    fn diagnostics(&self, uri: &str, version: i32) -> Vec<Value> {
        let msg = self.receive();
        assert_eq!(msg["method"], "textDocument/publishDiagnostics", "{msg}");
        assert_eq!(msg["params"]["uri"], uri);
        assert_eq!(msg["params"]["version"], version);
        msg["params"]["diagnostics"].as_array().unwrap().clone()
    }

    fn shutdown(mut self) {
        self.send(json!({"jsonrpc":"2.0","id":2,"method":"shutdown"}));
        assert_eq!(
            self.receive(),
            json!({"jsonrpc":"2.0","id":2,"result":null})
        );
        self.notify("exit", json!({}));
        self.finish();
    }

    fn finish(&mut self) {
        self.child.stdin.take();
        assert!(self.child.wait().unwrap().success());
        assert!(matches!(
            self.replies.recv_timeout(Duration::from_secs(5)),
            Err(mpsc::RecvTimeoutError::Disconnected)
        ));
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn range(line: usize, start: usize, end: usize) -> Value {
    json!({"start":{"line":line,"character":start},"end":{"line":line,"character":end}})
}

#[test]
fn replay_real_stdio_borrow_repair_and_close() {
    let mut client = Client::new();
    for line in include_str!("fixtures/lsp-loan.jsonl").lines() {
        let message: Value = serde_json::from_str(line).unwrap();
        client.frame(line);
        match message["method"].as_str().unwrap() {
            "initialize" => {
                let reply = client.receive();
                assert_eq!(reply["id"], 1);
                let caps = &reply["result"]["capabilities"];
                assert_eq!(caps["positionEncoding"], "utf-16");
                assert_eq!(caps["textDocumentSync"]["change"], 2);
            }
            "textDocument/didOpen" => {
                let problems = client.diagnostics(FILE, 1);
                let [d] = problems.as_slice() else {
                    panic!("{problems:?}")
                };
                assert_eq!(d["severity"], 1);
                assert_eq!(d["range"], range(3, 4, 8));
                assert!(d["message"].as_str().unwrap().contains("borrowed String"));
                let origin = &d["relatedInformation"][0]["location"];
                assert_eq!(origin["uri"], FILE);
                assert_eq!(origin["range"], range(1, 16, 17));
            }
            "textDocument/didChange" | "textDocument/didClose" => {
                assert!(client.diagnostics(FILE, 2).is_empty());
            }
            "shutdown" => assert_eq!(
                client.receive(),
                json!({"jsonrpc":"2.0","id":2,"result":null})
            ),
            _ => {}
        }
    }
    client.finish();
}

#[test]
fn changes_are_sequential_and_invalid_ranges_need_a_full_replacement() {
    let mut c = Client::new();
    let caps = c.init(
        json!({"general":{"positionEncodings":["other","utf-8"]}}),
        Value::Null,
    );
    assert_eq!(caps["positionEncoding"], "utf-8");
    c.open(FILE, ": main ( -- i32 ) 65 emit 1 0 / ;");
    assert!(c.diagnostics(FILE, 1).is_empty());
    c.change(FILE, 2, json!([{"text":LOAN.replace('é',"🦀")}]));
    let error = c.diagnostics(FILE, 2);
    assert!(error[0].get("relatedInformation").is_none());
    c.change(
        FILE,
        3,
        json!([
            {"range":range(1,5,9),"text":"z"},
            {"range":range(1,15,16),"text":"&mut"}
        ]),
    );
    assert_eq!(c.diagnostics(FILE, 3)[0]["range"], range(2, 9, 10));
    c.change(FILE, 3, json!([{"text":""}]));
    c.change(
        FILE,
        4,
        json!([
            {"range":range(1,5,6),"text":"🦀"},
            {"range":range(1,6,7),"text":"bad"}
        ]),
    );
    assert!(c.diagnostics(FILE, 4).is_empty());
    assert_eq!(c.receive()["method"], "window/logMessage");
    c.change(FILE, 5, json!([{"range":range(0,0,0),"text":"bad"}]));
    c.change(FILE, 6, json!([{"text":LOAN}]));
    assert_eq!(c.diagnostics(FILE, 6)[0]["range"], range(3, 4, 8));
    c.shutdown();
}

#[test]
fn shared_dependency_changes_refresh_callers_and_close_restores_the_backing_copy() {
    let mut c = Client::new();
    let second = "file:///second.kf";
    let module = "module: A pub : n ( -- i32 ) 7 ; ;module";
    c.init(
        json!({}),
        json!({"libraries":{(FILE):[LIB],(second):[LIB]},"sources":{(LIB):module}}),
    );
    for file in [FILE, second] {
        c.open(file, "use: A : main ( -- i32 ) n ;");
        assert!(c.diagnostics(file, 1).is_empty());
    }
    c.open(LIB, module);
    assert!(c.diagnostics(LIB, 1).is_empty());
    c.change(LIB, 2, json!([{"text":module.replace("pub ","")}]));
    assert_eq!(c.diagnostics(FILE, 1)[0]["range"], range(0, 25, 26));
    assert!(c.diagnostics(LIB, 2).is_empty());
    assert_eq!(c.diagnostics(second, 1)[0]["range"], range(0, 25, 26));
    c.notify("textDocument/didClose", json!({"textDocument":{"uri":LIB}}));
    assert!(c.diagnostics(LIB, 2).is_empty());
    for file in [FILE, second] {
        assert!(c.diagnostics(file, 1).is_empty());
    }
    c.shutdown();
}
