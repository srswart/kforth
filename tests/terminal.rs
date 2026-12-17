use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn terminal(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kforth"))
        .arg("repl")
        .env("PATH", "")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn piped_repl_supports_continuations_and_recovers() {
    let result = terminal(": square ( i32 -- i32 )\ndup * ;\n3 4 +\nsquare\n+\n.s\n");
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"ok\n[ 7 ]\n[ 49 ]\n[ 49 ]\n");
    assert!(String::from_utf8_lossy(&result.stderr).contains("underflow"));
}

#[test]
fn unfinished_definition_at_eof_is_an_error() {
    let result = terminal(": f ( -- )\n");
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("incomplete"));
}
