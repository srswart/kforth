use kforth::{check, repl::Session};

#[test]
fn declarations_are_typed_and_respect_source_order() {
    for (code, at, reason) in [
        ("3 variable n \"hello\" n !", "!", "expected i32"),
        ("3 variable n sample & n !", "!", "expected i32"),
        ("7 constant n 3 n !", "!", "Cell"),
        ("7 constant n n @", "@", "Cell"),
        ("42 0 !", "!", "Cell"),
        ("3 variable n n 1+", "1+", "expected i32"),
        ("3 variable n 2 constant N", "N", "duplicate"),
        (
            ": old ( -- i32 ) future @ ; 1 variable future",
            "future",
            "forward",
        ),
        ("1 variable SPACES", "SPACES", "standard library"),
        ("2 variable then", "then", "reserved"),
        ("7 variable main", "main", "main"),
        ("1 variable @", "@", "reserved"),
    ] {
        let e = Session::default().submit(code).unwrap_err();
        assert!(
            e.contains(&format!("at `{at}`")) && e.contains(reason),
            "{code}: {e}"
        );
    }
    let file = include_str!("fixtures/bad-cell.kf");
    let e = check(file).unwrap_err();
    assert_eq!(&file[e.span.clone()], "!");
    assert!(e.render("cells", file).starts_with("cells:2:22:"));
}

#[test]
fn integer_cells_are_local_to_a_session_and_never_forged() {
    let mut s = Session::default();
    assert_eq!(s.run(include_str!("fixtures/cells.kf")).unwrap(), "[ 10 ]");
    assert_eq!(s.submit("current fixed").unwrap(), "[ 10, 10, 7 ]");
    assert_eq!(s.submit("clear").unwrap(), "[ ]");
    assert_eq!(
        s.submit("88 -5 total ! total @ bonus").unwrap(),
        "[ 88, -5, 7 ]"
    );
    assert_eq!(s.submit("see total").unwrap(), "3 variable total");
    assert_eq!(s.submit("see bonus").unwrap(), "7 constant bonus");
    assert!(s.submit("4 total ! 1 0 /").is_err());
    assert_eq!(s.submit("total @").unwrap(), "[ 88, -5, 7, -5 ]");
    assert_eq!(
        Session::default()
            .run(include_str!("fixtures/cells.kf"))
            .unwrap(),
        "[ 10 ]"
    );
    s.submit("reset").unwrap();
    assert!(s.submit("total").is_err());
    s.submit("1 VaRiAbLe x 2 variable y").unwrap();
    assert_eq!(s.submit("0 IF x ELSE y THEN @").unwrap(), "[ 2 ]");
    assert_eq!(s.submit("x >R 9 R> ! X @").unwrap(), "[ 2, 9 ]");
    assert_eq!(s.submit("7 8 +").unwrap(), "[ 2, 9, 15 ]");
}
