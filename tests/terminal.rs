use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn terminal(input: &str) -> Output {
    terminal_with(&[], input)
}

fn terminal_with(options: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kforth"))
        .arg("repl")
        .args(options)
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

#[test]
fn image_demo_survives_a_bad_edit() {
    let result = terminal(
        ": negative ( Image -- Image ) &mut invert ; sample\ngrayscale\n& 0 0 red\ndrop negative\n: fresh ( -- i32 ) 1 ; &mut invert & -1 0 red\nsee fresh\n& 0 0 red\n",
    );
    assert!(result.status.success());
    let out = String::from_utf8(result.stdout).unwrap();
    assert!(out.contains("[ Image(256×256, RGBA8), 77 ]"));
    assert!(out.ends_with("[ Image(256×256, RGBA8), 178 ]\n"));
    let errors = String::from_utf8(result.stderr).unwrap();
    assert!(errors.contains("bounds") && errors.contains("unknown word"));
}

#[test]
fn arithmetic_failures_allow_correction_in_the_same_terminal() {
    let r = terminal("-17\n0 /mod\n5 /MOD\n-\n");
    assert!(r.status.success());
    assert_eq!(r.stdout, b"[ -17 ]\n[ -2, -3 ]\n[ 1 ]\n");
    assert!(
        String::from_utf8(r.stderr)
            .unwrap()
            .contains("division by zero")
    );
}

#[test]
fn the_console_keeps_a_mask_after_a_rejected_shift() {
    let r = terminal("7 8 <\n32 lshift\n42 and\n");
    assert!(r.status.success());
    assert_eq!(r.stdout, b"[ -1 ]\n[ 42 ]\n");
    assert!(String::from_utf8(r.stderr).unwrap().contains("shift count"));
}

#[test]
fn conditional_markers_continue_only_when_repairable() {
    let result = terminal("7\n1 IF\n0 ELSE\nreset\n.s\nthen\n: x ( -- ) IF ;\n9\n");
    assert!(result.status.success());
    assert_eq!(result.stdout, b"[ 7 ]\nSession reset\n[ ]\n[ 9 ]\n");
    let errors = String::from_utf8(result.stderr).unwrap();
    assert!(
        errors.contains("without IF") && errors.contains("expected `THEN`"),
        "{errors}"
    );
    let incomplete = terminal("1 IF\n42\n");
    assert!(!incomplete.status.success());
    assert!(String::from_utf8_lossy(&incomplete.stderr).contains("incomplete"));
}

#[test]
fn bad_conditional_reports_join_and_original_loan_in_current_input() {
    let r = terminal(": ok ( -- i32 ) 7 ;\nok\nsample 0 IF & ELSE THEN\n.s\n");
    assert_eq!(r.stdout, b"ok\n[ 7 ]\n[ 7 ]\n");
    let err = String::from_utf8(r.stderr).unwrap();
    assert!(
        err.contains("input:1:20: error at `THEN`")
            && err.contains("input:1:13: note: shared borrow"),
        "{err}"
    );
}

#[test]
fn multiline_conditionals_skip_traps_and_recover_from_selected_faults() {
    let r = terminal(
        ": choose ( i32 -- i32 ) iF\n1 0 / ElSe 7\nThEn ;\n77 0 choose\n2 choose\n.s\n0 IF\n12 ELSE\n13 THEN\n",
    );
    assert!(r.status.success());
    assert_eq!(r.stdout, b"ok\n[ 77, 7 ]\n[ 77, 7 ]\n[ 77, 7, 13 ]\n");
    assert_eq!(
        String::from_utf8_lossy(&r.stderr).trim(),
        "division by zero"
    );
}

#[test]
fn return_stack_operations_are_local_and_errors_preserve_the_data_stack() {
    let r = terminal("9 >R 4 R> -\n9 >r R@ r> +\n: d ( -- i32 ) depth ;\n7 >r d R>\n>r\nr>\n.s\n");
    assert_eq!(
        r.stdout,
        b"[ -5 ]\n[ -5, 18 ]\nok\n[ -5, 18, 2, 7 ]\n[ -5, 18, 2, 7 ]\n"
    );
    let err = String::from_utf8(r.stderr).unwrap();
    assert!(
        err.contains("unbalanced return stack") && err.contains("return stack underflow"),
        "{err}"
    );
}

#[test]
fn loop_continuation_cancels_and_misplaced_markers_fail_immediately() {
    let r = terminal(
        "3 BEGIN\ndup 0> WHILE\n1 IF 1- ELSE\nreset\n7\nBEGIN 1 WHILE UNTIL\nREPEAT\n.s\n",
    );
    assert_eq!(r.stdout, b"Session reset\n[ 7 ]\n[ 7 ]\n");
    let err = String::from_utf8(r.stderr).unwrap();
    assert!(
        err.contains("expected `REPEAT`") && err.contains("without BEGIN"),
        "{err}"
    );
    assert!(!terminal("0 BEGIN\n").status.success());
}

#[test]
fn multiline_loop_can_execute_nested_conditionals_and_recover() {
    let r = terminal(
        "42 3 BEGIN\ndup 0> WHILE\ndup 1 and IF 1- ELSE 2- THEN\nREPEAT\n0 BEGIN 1- dup 0<= UNTIL\nBEGIN 1 0 / UNTIL\n.s\n",
    );
    assert_eq!(r.stdout, b"[ 42, 0 ]\n[ 42, 0, -1 ]\n[ 42, 0, -1 ]\n");
    assert_eq!(
        String::from_utf8_lossy(&r.stderr).trim(),
        "division by zero"
    );
}

#[test]
fn terminal_prints_program_bytes_once_and_keeps_stack_inspection_explicit() {
    let result = terminal("99 65 emit cr\n60 emit 38 emit 62 emit 128578 emit -7 . cr\n.s\n");
    assert!(result.stderr.is_empty(), "{result:?}");
    assert_eq!(result.stdout, "A\n<&>🙂-7 \n[ 99 ]\n".as_bytes());
    let retry = terminal("65 emit 1 0 /\n65 emit cr\n66 emit\n");
    assert_eq!(retry.stdout, b"A\nB");
    assert_eq!(retry.stderr, b"division by zero\n");
}

#[test]
fn inspect_library_and_run_it_again_after_reset() {
    let result = terminal(
        "see spaces\n99 65 emit 3 spaces 66 emit cr\n.s\nreset\n65 emit 0 spaces 66 emit cr 7 . cr\n",
    );
    assert!(result.stderr.is_empty(), "{result:?}");
    let out = String::from_utf8(result.stdout).unwrap();
    assert!(out.contains("standard.kf") && out.contains("BEGIN"));
    assert!(
        out.ends_with("A   B\n[ 99 ]\nSession reset\nAB\n7 \n"),
        "{out:?}"
    );
}

#[test]
fn numeric_is_loaded_separately_from_import_and_preserves_the_console() {
    let out = terminal_with(
        &["--stdlib", "Numeric"],
        "9\n11 0 10 clamp\nuse: numeric\n11 0 10 clamp\n5 10 0 in-range?\n.s\n",
    );
    assert!(out.status.success(), "{out:?}");
    let errors = String::from_utf8(out.stderr).unwrap();
    assert_eq!(errors.matches("unknown word").count(), 1, "{errors}");
    assert!(out.stdout.ends_with(b"[ 9, 10, -1 ]\n"), "{:?}", out.stdout);
}

#[test]
fn terminal_keeps_prompt_state_outside_a_test() {
    let result = terminal(
        "7 variable n 42\ntest: a T{ 9 n ! 65 emit ->\n}T T{ n @ -> 7 }T ;\ntest: b T{ 9 n ! 1 -> 0 }T ;\ntest: c T{ drop -> trap }T ;\nn @\n",
    );
    assert!(result.status.success());
    assert_eq!(result.stdout, b"[ 42 ]\n2 passed, 0 failed\n[ 42, 7 ]\n");
    let errors = String::from_utf8(result.stderr).unwrap();
    assert!(
        errors.contains("expected [0], actual [1]") && errors.contains("underflow"),
        "{errors}"
    );
}
