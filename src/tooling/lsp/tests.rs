use super::*;

const FILE: &str = "untitled:one";

fn open(pull: bool) -> Server {
    let mut s = Server::default();
    s.dispatch(json!({"jsonrpc":"2.0","id":"init","method":"initialize",
        "params":{"capabilities":{},"initializationOptions":{"pullDiagnostics":pull}}}));
    s.dispatch(json!({"jsonrpc":"2.0","method":"initialized","params":{}}));
    s.dispatch(json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{
        "textDocument":{"uri":FILE,"version":1,"text":include_str!("../../../tests/fixtures/loan-error.kf")}}}));
    assert_eq!(s.out.len(), 1);
    s.out.clear();
    s
}

fn request(s: &mut Server, id: i32) {
    s.dispatch(
        json!({"jsonrpc":"2.0","id":id,"method":"textDocument/diagnostic",
        "params":{"textDocument":{"uri":FILE}}}),
    );
}

#[test]
fn cancelled_request_cannot_answer_a_new_request_for_the_same_revision() {
    let mut s = open(true);
    request(&mut s, 8);
    let late = s.start().unwrap().execute();
    s.notify("$/cancelRequest", &json!({"id":8}));
    request(&mut s, 9);
    s.complete(late);
    assert_eq!(s.out.len(), 1);
    assert_eq!(s.out[0]["id"], 8);
    assert_eq!(s.out[0]["error"]["code"], -32800);
    let fresh = s.start().unwrap().execute();
    s.complete(fresh);
    assert_eq!(s.out[1]["id"], 9);
    assert_eq!(s.out[1]["result"]["items"][0]["severity"], 1);
}

#[test]
fn cancellation_of_one_reader_preserves_the_other_and_close_stops_work() {
    let mut s = open(true);
    request(&mut s, 3);
    let job = s.start().unwrap();
    request(&mut s, 4);
    s.notify("$/cancelRequest", &json!({"id":3}));
    s.complete(job.execute());
    assert_eq!(s.out[1]["id"], 4);
    assert_eq!(s.out[1]["result"]["kind"], "full");
    request(&mut s, 5);
    let job = s.start().unwrap();
    s.notify(
        "textDocument/didClose",
        &json!({"textDocument":{"uri":FILE}}),
    );
    assert_eq!(s.out[2]["error"]["code"], -32801);
    let result = job.execute();
    assert!(result.is_none());
    s.complete(result);
    assert_eq!(s.out.len(), 3);
    assert!(s.start().is_none());
}

#[test]
fn obsolete_pushes_never_reopen_a_closed_document() {
    let mut s = open(false);
    let first = s.start().unwrap().execute();
    for version in 2..=5 {
        s.notify(
            "textDocument/didChange",
            &json!({"textDocument":{"uri":FILE,"version":version},
            "contentChanges":[{"text":": main ( -- i32 ) 65 emit 1 0 / ;"}]}),
        );
        assert!(s.start().is_none());
    }
    s.complete(first);
    assert!(s.out.is_empty());
    let current = s.start().unwrap().execute();
    s.complete(current);
    assert_eq!(s.out[0]["params"]["version"], 5);
    assert_eq!(s.out[0]["params"]["diagnostics"], json!([]));
    s.notify(
        "textDocument/didChange",
        &json!({"textDocument":{"uri":FILE,"version":6},"contentChanges":[{"text":"broken"}]}),
    );
    let late = s.start().unwrap().execute();
    s.notify(
        "textDocument/didClose",
        &json!({"textDocument":{"uri":FILE}}),
    );
    s.complete(late);
    assert_eq!(s.out.len(), 2);
    assert_eq!(s.out[1]["params"]["version"], 6);
    assert_eq!(s.out[1]["params"]["diagnostics"], json!([]));
}

#[test]
fn utf16_rejects_a_split_surrogate_without_applying_earlier_changes() {
    let mut s = open(false);
    let before = s.docs.as_ref().unwrap().workspace.snapshot();
    s.notify(
        "textDocument/didChange",
        &json!({
        "textDocument":{"uri":FILE,"version":2},
        "contentChanges":[{"text":"🦀"},{"text":"x","range":{
            "start":{"line":0,"character":1},"end":{"line":0,"character":2}}}]}),
    );
    assert_eq!(
        before.text(FILE),
        s.docs.as_ref().unwrap().workspace.snapshot().text(FILE)
    );
    assert_eq!(s.out[0]["params"]["diagnostics"], json!([]));
    s.notify(
        "textDocument/didChange",
        &json!({"textDocument":{"uri":FILE,"version":3},"contentChanges":[{"text":""}]}),
    );
    let fixed = s.start().unwrap().execute();
    s.complete(fixed);
    assert_eq!(s.out.last().unwrap()["params"]["version"], 3);
}

#[test]
fn closing_an_unsaved_document_releases_its_identity_but_keeps_pending_snapshots() {
    let mut s = open(false);
    let before = s.start().unwrap();
    s.notify(
        "textDocument/didClose",
        &json!({"textDocument":{"uri":FILE}}),
    );
    assert!(before.snapshot.text(FILE).is_some());
    assert!(!s.docs.unwrap().workspace.0.documents.contains_key(FILE));
}

#[test]
fn cancellation_of_hover_does_not_cancel_the_pending_diagnostic_push() {
    let mut s = open(false);
    let job = s.start().unwrap();
    s.request(
        json!(11),
        "textDocument/hover",
        &json!({"textDocument":{"uri":FILE},"position":{"line":3,"character":4}}),
    );
    s.notify("$/cancelRequest", &json!({"id":11}));
    s.complete(job.execute());
    assert_eq!(s.out[0]["error"]["code"], -32800);
    assert_eq!(s.out[1]["method"], "textDocument/publishDiagnostics");
    assert_eq!(s.out[1]["params"]["version"], 1);
}

#[test]
fn pending_definition_is_superseded_and_broken_edits_have_no_query_base() {
    let mut s = open(true);
    let params = json!({"textDocument":{"uri":FILE},"position":{"line":0,"character":1}});
    s.request(json!(8), "textDocument/definition", &params);
    let late = s.start().unwrap().execute();
    s.notify("textDocument/didChange", &json!({"textDocument":{"uri":FILE,"version":2},
        "contentChanges":[{"range":{"start":{"line":123,"character":1},"end":{"line":123,"character":2}},"text":"x"}]}));
    s.complete(late);
    assert_eq!(s.out[0]["error"]["code"], -32801);
    assert_eq!(s.out[1]["method"], "window/logMessage");
    s.request(json!(9), "textDocument/hover", &params);
    assert_eq!(s.out.last().unwrap()["error"]["code"], -32602);
    assert!(s.start().is_none());
}

#[test]
fn late_law_results_cannot_overwrite_a_repair() {
    let mut s = open(false);
    let edit = |version, text: &str| json!({"textDocument":{"uri":FILE,"version":version},"contentChanges":[{"text":text}]});
    s.notify(
        "textDocument/didChange",
        &edit(2, "law: bad ( n i32 -- i32 ) n 0= ;"),
    );
    s.request(
        json!(3),
        "textDocument/codeAction",
        &json!({"textDocument":{"uri":FILE}}),
    );
    let action = s.out.pop().unwrap()["result"][0].clone();
    s.request(json!(4), "workspace/executeCommand", &action);
    let late = s.start().unwrap().execute();
    s.notify(
        "textDocument/didChange",
        &edit(3, "law: fixed ( n i32 -- i32 ) n n = ;"),
    );
    s.complete(late);
    assert_eq!(s.out.len(), 1);
    assert_eq!(s.out[0]["error"]["code"], -32801);
    let current = s.start().unwrap().execute();
    s.complete(current);
    assert_eq!(s.out[1]["params"]["diagnostics"], json!([]));
}
