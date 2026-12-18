use kforth::{check, repl::Session};

#[test]
fn records_pack_in_declaration_order_and_preserve_a_prefix() {
    let mut s = Session::default();
    assert_eq!(
        s.run(include_str!("../examples/records.kf")).unwrap(),
        "[ 37 ]"
    );
    assert_eq!(s.submit("3 7 score").unwrap(), "[ 37, 40 ]");
    assert_eq!(s.submit("-2 8 POINT").unwrap(), "[ 37, 40, Point(-2, 8) ]");
    s.submit(": tens ( point -- i32 ) Point.X 10 * ;").unwrap();
    assert_eq!(
        s.submit("dup tens swap point.*").unwrap(),
        "[ 37, 40, -20, -2, 8 ]"
    );
    assert!(s.submit("see point").unwrap().contains("x i32 y i32"));
    assert!(s.submit("see Point.y").unwrap().contains("Point -- i32"));
}

#[test]
fn records_are_nominal_and_reject_bad_fields_and_crossing_the_abi() {
    for (src, msg) in [
        (
            "record: Point ( x i32 ) ; record: Size ( x i32 ) ; : wrong ( Size -- Point ) ;",
            "expected Point, found Size",
        ),
        (
            "record: Point ( x i32 ) ; : wrong ( Point -- i32 ) Point.z ;",
            "unknown field",
        ),
        ("record: P ( x i32 X i32 ) ;", "duplicate field"),
        ("record: P ( ) ;", "empty record"),
        ("record: P ( x P ) ;", "type"),
        (
            "record: P ( x i32 ) ; export : wrong ( P -- i32 ) P.x ;",
            "export",
        ),
        ("record: P ( x i32 ) ; : P.x ( -- ) ;", "conflict"),
        (": P.x ( -- ) ; record: P ( x i32 ) ;", "conflict"),
        (
            "record: P ( x i32 ) ; : wrong ( -- P ) \"hi\" string P ;",
            "expected i32",
        ),
        (
            "record: P ( x i32 ) ; : wrong ( P -- i32 ) dup 1 if P.x else drop 3 then ;",
            "stack effect",
        ),
    ] {
        let e = check(src).unwrap_err();
        assert!(e.message.contains(msg), "{src}: {e:?}");
    }
}

#[test]
fn copy_permission_and_loan_checks_follow_nested_owners() {
    let mut s = Session::default();
    s.submit("record: Note ( body String ) ; record: Box ( n Note tag i32 ) ;")
        .unwrap();
    s.submit("\"hé\" string").unwrap();
    assert!(
        s.submit("& swap Note")
            .unwrap_err()
            .contains("borrowed String")
    );
    let before = s.submit("Note 7 Box").unwrap();
    for (src, msg) in [
        ("dup", "owned Box"),
        ("1 over", "owned Box"),
        (">r r@", "owned Box"),
        ("& Box.n", "borrow"),
        ("& swap Box.*", "borrowed Box"),
        ("& swap drop", "borrowed Box"),
        ("Box.n dup", "owned Note"),
        ("Box.n Note.body \"!!\" append 1 0 /", "zero"),
    ] {
        assert!(s.submit(src).unwrap_err().contains(msg), "{src}");
        assert_eq!(s.submit(".s").unwrap(), before);
    }
    assert_eq!(
        s.submit("& Box.tag swap Box.* swap Note.body & len nip")
            .unwrap(),
        "[ 7, 7, 3 ]"
    );
}

#[test]
fn record_layout_and_retained_memory_are_bounded() {
    let mut s = Session::default();
    s.submit("record: B ( data Buffer ) ;").unwrap();
    s.submit("1048576 buffer B 1048576 buffer B").unwrap();
    assert!(s.submit("1 buffer B").unwrap_err().contains("2 MiB"));
    s.submit("clear").unwrap();
    s.submit("record: Photo ( img Image ) ;").unwrap();
    for _ in 0..32 {
        s.submit("sample Photo").unwrap();
    }
    assert!(s.submit("sample Photo").unwrap_err().contains("8 MiB"));
    let mut layout = "record: A0 ( x i32 ) ; ".to_owned();
    for n in 0..8 {
        layout += &format!("record: A{} ( x A{n} y A{n} ) ; ", n + 1);
    }
    assert!(check(&layout).unwrap_err().message.contains("layout"));
}

#[test]
fn record_owners_cross_calls_branches_loops_and_saved_tokens() {
    let mut s = Session::default();
    s.submit("record: W ( x String ) ; : read ( W -- i32 ) W.x & len nip ;")
        .unwrap();
    s.submit(": pass ( W -- W ) begin W.* W true until ;")
        .unwrap();
    s.submit("\"ok\" string W 1 if pass else drop \"z\" string W then ' read")
        .unwrap();
    s.submit("record: P ( a i32 ) ;").unwrap();
    assert_eq!(s.submit("execute").unwrap(), "[ 2 ]");
}

#[test]
fn declarations_continue_and_compiled_templates_relocate_field_operations() {
    let mut s = Session::default();
    assert_eq!(s.feed("record: Coord ( x i32").unwrap(), None);
    assert_eq!(s.feed("y i32 ) ;").unwrap().as_deref(), Some("ok"));
    s.submit("compiler: first! ( Coord -- i32 ) postpone Coord.x ;")
        .unwrap();
    s.submit("define: add-x ( Coord -- i32 ) first! param + ; 2 make add-x plus")
        .unwrap();
    assert_eq!(s.submit("3 9 Coord plus").unwrap(), "[ 5 ]");
    assert!(s.submit("record: Coord ( z i32 ) ;").is_err());
    assert_eq!(s.submit("8 4 Coord Coord.y").unwrap(), "[ 5, 4 ]");
    s.submit("reset").unwrap();
    assert!(s.submit(": stale ( Coord -- ) drop ;").is_err());
}

#[test]
fn records_cannot_hide_text_from_the_retained_stack_limit() {
    let mut s = Session::default();
    s.submit("record: Message ( text String ) ;").unwrap();
    let line = format!("\"{}\" string Message", "x".repeat(32768));
    for _ in 0..32 {
        s.submit(&line).unwrap();
    }
    assert!(
        s.submit("\"y\" string Message")
            .unwrap_err()
            .contains("1 MiB")
    );
}
