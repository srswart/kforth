use kforth::repl::Session;

#[test]
fn definitions_and_values_persist_without_replaying_effects() {
    let mut s = Session::default();
    assert_eq!(s.submit("3 4 +").unwrap(), "[ 7 ]");
    s.submit(": square ( i32 -- i32 ) dup * ;").unwrap();
    assert_eq!(s.submit("square").unwrap(), "[ 49 ]");
    s.submit("\"Hi\" string").unwrap();
    s.submit("&mut \"!\" push").unwrap();
    assert_eq!(s.submit("& len").unwrap(), r#"[ 49, String("Hi!"), 3 ]"#);
    assert!(s.submit("words").unwrap().contains("square"));
    assert!(s.submit("see square").unwrap().contains("dup *"));
    assert!(s.submit("see len").unwrap().contains("&String"));
    assert!(s.submit("help").unwrap().contains("reset"));
    s.submit("clear").unwrap();
    assert_eq!(s.submit("2 square").unwrap(), "[ 4 ]");
    s.submit("reset").unwrap();
    assert!(s.submit("square").is_err());
    assert_eq!(s.submit(".s").unwrap(), "[ ]");
}

#[test]
fn failures_preserve_dictionary_and_stack_and_point_into_this_input() {
    let mut s = Session::default();
    s.submit(": ok ( -- ) ; \"é\" string").unwrap();
    let e = s.submit("& swap drop").unwrap_err();
    assert!(e.contains("1:8: error") && e.contains("1:1: note"), "{e}");
    for bad in ["&", "dup", ": bad ( -- ) ; 5 +", "bad", ": ok ( -- ) ;"] {
        assert!(s.submit(bad).is_err(), "{bad}");
    }
    assert_eq!(s.submit(".s").unwrap(), r#"[ String("é") ]"#);
    let mut costly = String::from(": w0 ( -- ) ; ");
    for i in 1..24 {
        costly.push_str(&format!(": w{i} ( -- ) w{0} w{0} ; ", i - 1));
    }
    assert!(
        s.submit(&(costly + "&mut \"x\" push w23"))
            .unwrap_err()
            .contains("budget")
    );
    assert!(s.submit("w0").is_err());
    assert_eq!(s.submit("ok").unwrap(), r#"[ String("é") ]"#);
}

#[test]
fn continuation_is_syntax_aware_and_editor_runs_are_atomic() {
    let mut s = Session::default();
    assert_eq!(s.feed(": greet ( String -- String )").unwrap(), None);
    assert_eq!(s.feed("\";\" append").unwrap(), None);
    assert!(s.feed(";").unwrap().is_some());
    assert_eq!(
        s.submit("\"a\" string greet").unwrap(),
        r#"[ String("a;") ]"#
    );
    assert!(s.run("1 +").is_err());
    assert!(s.submit("see greet").is_ok());
    for _ in 0..2 {
        assert_eq!(
            s.run(include_str!("../examples/math.kf")).unwrap(),
            "[ 49 ]"
        );
    }
    assert_eq!(s.submit("2 square").unwrap(), "[ 49, 4 ]");
    assert!(s.submit("see greet").is_err());
}

#[test]
fn offsets_follow_the_current_input_across_crlf_and_utf8() {
    let mut s = Session::default();
    s.submit(": x ( -- ) \"🌃\" drop ;").unwrap();
    let e = s.submit("\"é\" string &\r\nswap drop").unwrap_err();
    assert!(e.contains("2:6: error") && e.contains("1:12: note"), "{e}");
    assert_eq!(s.feed(": x ( --").unwrap(), None);
    assert_eq!(s.feed("reset").unwrap().unwrap(), "Session reset");
    assert!(!s.continuing());
}

#[test]
fn limits_reject_candidates_and_allow_the_next_command() {
    let mut s = Session::default();
    s.submit("6").unwrap();
    let mut chain = String::from(": word0 ( -- ) ; ");
    for i in 1..66 {
        chain.push_str(&format!(": word{i} ( -- ) word{} ; ", i - 1));
    }
    let large = format!("\"{}\"", "x".repeat(60000));
    for (input, reason) in [
        (" ".repeat(65537), "input"),
        (
            format!(": foo ( -- ){};", " ".repeat(65536 - ": foo ( -- );".len())),
            "dictionary",
        ),
        ("1 ".repeat(1024), "stack"),
        (format!("{large} {}", "dup ".repeat(20)), "stack text"),
        (
            format!("{large} string {}", "clone drop ".repeat(75)),
            "text budget",
        ),
        (chain + "word65", "call depth"),
    ] {
        let err = s.submit(&input).unwrap_err();
        assert!(err.contains(reason), "{err}");
        assert_eq!(s.submit(".s").unwrap(), "[ 6 ]");
    }
    assert_eq!(s.submit("7 *").unwrap(), "[ 42 ]");
}
