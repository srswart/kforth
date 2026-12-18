use kforth::{check, checker::Origin, repl::Session};

#[test]
fn identity_checks_each_type_once_and_shows_the_concrete_effects() {
    let src = include_str!("../examples/generics.kf");
    let mut s = Session::default();
    assert_eq!(s.run(src).unwrap(), "[ 42 ]");
    let info = s.submit("see keep").unwrap();
    for hint in ["T -- T", "i32 -- i32", "Label -- Label"] {
        assert!(info.contains(hint), "{info}");
    }
    assert_eq!(
        s.submit("99 \"é\" string keep & len nip").unwrap(),
        "[ 42, 99, 2 ]"
    );
    assert!(s.submit("see keep").unwrap().contains("String -- String"));
    let source = format!("{src} : again ( i32 -- i32 ) keep keep ;");
    let m = check(&source).unwrap();
    assert_eq!(m.words().len(), 5);
    assert_eq!(
        m.linked_words()
            .iter()
            .filter(|w| matches!(w.origin, Origin::Instance))
            .count(),
        2
    );
}

#[test]
fn generic_copy_checks_are_independent_of_specialization_order() {
    for bad_first in [true, false] {
        let mut s = Session::default();
        s.submit("record: Note ( body String ) ; generic: copy-test ( T -- T ) dup drop ;")
            .unwrap();
        if !bad_first {
            s.submit("2 copy-test").unwrap();
        }
        let prior = s.submit(".s").unwrap();
        let error = s.submit("\"oops\" string Note copy-test").unwrap_err();
        assert!(
            error.contains("owned Note") && error.contains("copy-test") && error.contains("dup"),
            "{error}"
        );
        assert_eq!(s.submit(".s").unwrap(), prior);
        assert!(!s.submit("see copy-test").unwrap().contains("Note -- Note"));
        assert!(s.submit("3 copy-test").unwrap().ends_with("3 ]"));
    }
}

#[test]
fn repeated_parameters_agree_and_loans_cannot_escape() {
    let mut s = Session::default();
    s.submit("generic: choose ( T T i32 -- T ) if drop else nip then ; generic: first ( T U -- T ) drop ;").unwrap();
    assert_eq!(
        s.submit("4 8 0 choose 7 \"s\" string first").unwrap(),
        "[ 8, 7 ]"
    );
    assert_eq!(
        s.submit("\"a\" string \"bb\" string 1 choose & len nip")
            .unwrap(),
        "[ 8, 7, 1 ]"
    );
    assert_eq!(s.submit("7 3 first").unwrap(), "[ 8, 7, 1, 7 ]");
    let info = s.submit("see first").unwrap();
    assert!(
        info.contains("i32 i32 -- i32") && info.contains("i32 String -- i32"),
        "{info}"
    );
    for (src, msg) in [
        ("1 \"a\" string 1 choose", "expected i32"),
        ("\"hi\" string & 1 first", "reference"),
        ("\"hi\" string & swap 7 first", "borrowed String"),
        ("1 choose", "underflow"),
        ("' choose", "user word"),
    ] {
        s.submit("clear").unwrap();
        let err = s.submit(src).unwrap_err();
        assert!(err.contains(msg), "{src} -> {err}");
    }
}

#[test]
fn generic_bodies_resolve_in_source_order_and_check_their_declared_result() {
    for (src, msg) in [
        ("generic: x ( i32 -- i32 ) ;", "type parameter"),
        ("generic: x ( T -- U ) ;", "unbound"),
        (
            "generic: x ( T -- T ) later ; : later ( i32 -- i32 ) ;",
            "forward",
        ),
        ("generic: x ( T -- T ) x ;", "recursive"),
        ("generic: x ( T -- T ) if unknown then ;", "unknown"),
        (
            "generic: x ( T -- T ) drop 0 ; : fail ( String -- String ) x ;",
            "expected String",
        ),
        ("generic: x ( T -- T ) ; [ 1 x ] constant n", "compile time"),
        (
            "generic: keep ( T -- T ) ; : wrap ( i32 -- i32 ) keep ; [ 1 wrap ] constant bad",
            "compile time",
        ),
    ] {
        let e = check(src).unwrap_err();
        assert!(e.message.contains(msg), "{src}: {e:?}");
    }
}

#[test]
fn nested_generic_calls_preserve_depth_and_saved_execution_tokens() {
    let mut s = Session::default();
    s.submit(
        "generic: probe-depth ( T -- i32 ) depth nip ; generic: count ( T -- i32 ) probe-depth ;",
    )
    .unwrap();
    s.submit(": next ( i32 -- i32 ) 1+ ; 9 ' next").unwrap();
    s.submit(": test ( String -- i32 ) count ;").unwrap();
    assert_eq!(s.submit("execute \"hi\" string test").unwrap(), "[ 10, 2 ]");
    assert_eq!(s.submit("7 count").unwrap(), "[ 10, 2, 3 ]");
    s.submit("compiler: in! ( i32 -- i32 ) postpone count ; : foo ( i32 -- i32 ) in! ;")
        .unwrap();
    assert_eq!(s.submit("1 foo").unwrap(), "[ 10, 2, 3, 4 ]");
}

#[test]
fn specialization_has_shared_work_and_depth_limits() {
    let mut s = Session::default();
    s.submit("generic: id ( T -- T ) ; 3 id").unwrap();
    let repeated = "id ".repeat(320);
    assert_eq!(s.submit(&repeated).unwrap(), "[ 3 ]");
    let mut defs = String::new();
    for i in 0..257 {
        defs += &format!("generic: g{i} ( T -- T ) ; ");
    }
    defs += ": all ( i32 -- i32 ) ";
    for i in 0..257 {
        defs += &format!("g{i} ");
    }
    defs += ";";
    assert!(s.submit(&defs).unwrap_err().contains("256"));
    assert_eq!(s.submit("id").unwrap(), "[ 3 ]");
    let mut chain = "generic: h0 ( T -- T ) ; ".to_string();
    for i in 0..34 {
        chain += &format!("generic: h{} ( T -- T ) h{i} ; ", i + 1);
    }
    chain += ": too-deep ( i32 -- i32 ) h34 ;";
    assert!(check(&chain).unwrap_err().message.contains("depth"));
}

#[test]
fn new_specializations_share_nesting_with_control_flow() {
    for (open, close) in [("1 if ", "then "), ("begin ", "1 until ")] {
        for n in [30, 31] {
            let src = format!(
                "generic: inner ( T -- T ) ; generic: outer ( T -- T ) {}inner {}; : main ( -- i32 ) 3 outer ;",
                open.repeat(n),
                close.repeat(n)
            );
            if n == 30 {
                check(&src).unwrap();
            } else {
                assert!(check(&src).unwrap_err().message.contains("depth"));
            }
        }
    }
}
