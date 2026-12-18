use kforth::{check, checker::Op, repl::Session};

#[test]
fn computed_constants_publish_a_literal_and_share_the_staging_budget() {
    let code = include_str!("fixtures/computed.kf");
    let module = check(code).unwrap();
    let body = &module.words()[1].instructions;
    assert_eq!(body.len(), 1);
    assert_eq!(body[0].op, Op::Integer(42));
    let mut s = Session::default();
    assert_eq!(s.run(code).unwrap(), "[ 43 ]");
    assert_eq!(
        s.submit("[ depth ] constant d d answer").unwrap(),
        "[ 43, 0, 42 ]"
    );
    assert!(s.submit("see answer").unwrap().contains("six 7 *"));
    s.submit(": count ( i32 -- i32 ) begin 1- dup 0= until ; define: lit ( -- i32 ) param ;")
        .unwrap();
    s.submit("[ 600 count ] constant a").unwrap();
    assert!(
        s.submit("[ 600 count ] make lit b")
            .unwrap_err()
            .contains("budget")
    );
    assert_eq!(
        s.submit("[ a 3 + ] make lit b b").unwrap(),
        "[ 43, 0, 42, 3 ]"
    );
}

#[test]
fn computed_failures_are_located_and_atomic() {
    let mut s = Session::default();
    s.submit("77").unwrap();
    for (src, why) in [
        ("[ 1 2 ] constant bad", "exactly one"),
        ("[ 3 0 / ] constant bad", "division by zero"),
        ("[ 0 IF 65 emit THEN 3 ] constant bad", "not allowed"),
        ("[ later ] constant bad 2 constant later", "forward"),
        ("[ bad ] constant bad", "recursive"),
    ] {
        let e = s.submit(src).unwrap_err();
        assert!(e.contains(why) && e.contains("generating `bad`"), "{e}");
        assert!(s.submit("see bad").is_err());
        assert_eq!(s.submit(".s").unwrap(), "[ 77 ]");
    }
    assert!(s.submit("[ 5 ] constant n 1 0 /").is_err());
    assert_eq!(s.submit("[ 9 ] CONSTANT n n").unwrap(), "[ 77, 9 ]");
    assert!(s.submit("[ 1 ] variable x").is_err());
}

#[test]
fn named_captures_use_stack_order_and_preserve_independent_values() {
    let mut s = Session::default();
    assert_eq!(
        s.run(include_str!("fixtures/affine.kf")).unwrap(),
        "[ -32 ]"
    );
    assert_eq!(
        s.submit("4 twice-plus-three 4 reverse-scale").unwrap(),
        "[ -32, 11, -11 ]"
    );
    let text = s.submit("see twice-plus-three").unwrap();
    assert!(
        text.contains("scale=2") && text.contains("offset=3"),
        "{text}"
    );
    s.submit("define: choose captures( a i32 B i32 ) ( i32 -- i32 ) IF param A ELSE param b param B + THEN ;").unwrap();
    assert_eq!(
        s.submit("[ 7 dup 1+ ] make choose pick-two 0 pick-two 1 pick-two")
            .unwrap(),
        "[ -32, 11, -11, 16, 7 ]"
    );
    s.submit("define: one captures( x i32 ) ( -- i32 ) param x ; 2 make one two")
        .unwrap();
    assert!(s.submit("two").unwrap().ends_with(", 2 ]"));
}

#[test]
fn reject_bad_capture_contracts_at_definition_or_application() {
    let mut s = Session::default();
    s.submit("define: add-pair captures( a i32 b i32 ) ( -- i32 ) param a param b + ;")
        .unwrap();
    for (code, why) in [
        ("define: bad captures( ) ( -- ) ;", "empty"),
        (
            "define: bad captures( a i32 A i32 ) ( -- i32 ) param a ;",
            "duplicate",
        ),
        (
            "define: bad captures( text String ) ( -- String ) param text ;",
            "i32",
        ),
        (
            "define: bad captures( a i32 ) ( -- i32 ) param missing ;",
            "unknown capture",
        ),
        ("define: bad captures( a i32 ) ( -- i32 ) 1 ;", "unused"),
        (
            "define: bad captures( a i32 ) ( -- i32 ) param ;",
            "capture name",
        ),
        ("[ 1 ] make add-pair bad", "2 i32"),
        ("1 make add-pair bad", "2 i32"),
        ("[ 3 4 5 ] make add-pair bad", "2 i32"),
        ("[ 3 \"a\" string ] make add-pair bad", "not allowed"),
    ] {
        let e = s.submit(code).unwrap_err();
        assert!(e.contains(why), "{code}: {e}");
        assert!(s.submit("see bad").is_err());
    }
}
