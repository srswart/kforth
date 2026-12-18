use kforth::{check, checker::Op, repl::Session};

const ADDERS: &str = include_str!("fixtures/generated.kf");

#[test]
fn defining_words_capture_independent_literals_in_checked_code() {
    let module = check(ADDERS).unwrap();
    let ops = |index: usize| {
        module.words()[index]
            .instructions
            .iter()
            .map(|i| i.op)
            .collect::<Vec<_>>()
    };
    assert_eq!(ops(1), ops(3));
    assert_eq!(ops(2), [Op::Integer(10), Op::Add]);
    let mut s = Session::default();
    assert_eq!(s.run(ADDERS).unwrap(), "[ 17 ]");
    assert_eq!(
        s.submit("-4 make ADDER subtract-four 5 subtract-four")
            .unwrap(),
        "[ 17, 1 ]"
    );
    assert_eq!(s.submit("clear").unwrap(), "[ ]");
    assert_eq!(s.submit("5 ADD-two add-ten").unwrap(), "[ 17 ]");
    s.submit("define: choose ( i32 -- i32 ) IF param ELSE 0 THEN ; 9 make choose nine")
        .unwrap();
    assert_eq!(s.submit("1 nine 0 nine").unwrap(), "[ 17, 9, 0 ]");
}

#[test]
fn definitions_reject_collisions_bad_bodies_and_partial_publication() {
    let mut s = Session::default();
    s.run(ADDERS).unwrap();
    for (code, why) in [
        ("1 make adder ADD-TWO", "duplicate"),
        ("1 make adder spaces", "standard library"),
        ("1 make adder +", "reserved"),
        ("1 make adder main", "main"),
        ("1 make missing oops", "unknown template"),
        ("1 make handwritten oops", "defining word"),
        (
            "1 make later oops define: later ( -- i32 ) param ;",
            "earlier",
        ),
        ("define: bad ( i32 -- i32 ) param ;", "stack effect"),
        (
            "define: bad ( Buffer -- ) & >R drop R> drop param drop ;",
            "borrowed Buffer",
        ),
        ("define: bad ( -- i32 ) 1 ;", "param"),
        ("2147483648 make adder oops", "32-bit"),
        ("5 adder", "defining word"),
        ("param", "defining word"),
        ("2 make adder fresh 1 make missing oops", "unknown template"),
        ("2 make adder fresh 1 0 /", "division by zero"),
    ] {
        let err = s.submit(code).unwrap_err();
        assert!(err.contains(why), "{code}: {err}");
        assert!(s.submit("see fresh").is_err());
        assert_eq!(s.submit(".s").unwrap(), "[ 17 ]");
    }
    assert_eq!(s.submit("5 add-two").unwrap(), "[ 17, 7 ]");
}

#[test]
fn a_dictionary_has_a_bounded_number_of_specializations() {
    let mut s = Session::default();
    let entries = (0..256)
        .map(|i| format!("{i} make maker w{i}\n"))
        .collect::<String>();
    s.submit(&format!("define: maker ( -- i32 ) param ; {entries}"))
        .unwrap();
    assert!(s.submit("1 make maker extra").unwrap_err().contains("256"));
    assert_eq!(s.submit("w255 w0").unwrap(), "[ 255, 0 ]");
    assert!(s.submit("see extra").is_err());
}

const TOKENS: &str = include_str!("fixtures/tokens.kf");

#[test]
fn execution_tokens_keep_their_effect_and_respect_the_caller_prefix() {
    let mut s = Session::default();
    assert_eq!(s.run(TOKENS).unwrap(), "[ 82 ]");
    s.submit("clear").unwrap();
    assert_eq!(
        s.submit("7 41 -1 choose 41 0 choose").unwrap(),
        "[ 7, 42, 40 ]"
    );
    s.submit("clear").unwrap();
    assert_eq!(s.submit("10 nested no-args owner").unwrap(), "[ 12, 0, 4 ]");
    s.submit("clear").unwrap();
    s.submit("41 ' INC").unwrap();
    s.submit(": later ( i32 -- i32 ) 9 + ;").unwrap();
    assert!(s.run(": bad ( -- ) 42 execute ;").is_err());
    assert_eq!(s.submit("dup >R execute R> execute").unwrap(), "[ 43 ]");
    s.submit("' inc").unwrap();
    s.submit("reset").unwrap();
    s.submit(": inc ( -- i32 ) 100 ;").unwrap();
    assert!(s.submit("execute").is_err());
    s.submit("' inc").unwrap();
    s.run(": inc ( -- i32 ) 999 ;").unwrap();
    assert!(s.submit("execute").is_err());
}

#[test]
fn token_checks_cover_both_paths_and_owner_loans() {
    let mut s = Session::default();
    s.run(TOKENS).unwrap();
    for (code, why) in [
        ("1 execute", "execution token"),
        ("' bogus", "unknown"),
        ("' dup", "user word"),
        ("' space", "user word"),
        ("' adder", "user word"),
        ("0 variable x ' x", "user word"),
        ("0 IF ' inc ELSE ' size THEN", "token effect"),
        ("0 IF ' inc ELSE ' discard THEN", "token effect"),
        ("0 IF ' inc ELSE ' zero THEN", "token effect"),
        ("4 buffer & >R ' size execute R> drop", "borrowed Buffer"),
        (
            ": consume ( String -- ) drop ; \"x\" string & swap ' consume execute drop",
            "borrowed String",
        ),
        ("4 buffer ' inc execute", "expected i32"),
        (": early ( -- ) ' late drop ; : late ( -- ) ;", "forward"),
        (": self ( -- ) ' self execute ;", "recursive"),
        ("export : leak ( -- i32 ) ' inc ;", "expected i32"),
        (": execute ( -- ) ;", "reserved"),
        (": ' ( -- ) ;", "reserved"),
    ] {
        let err = s.submit(code).unwrap_err();
        assert!(err.contains(why), "{code}: {err}");
        assert_eq!(s.submit(".s").unwrap(), "[ 82 ]");
    }
    assert_eq!(
        s.submit("4 buffer & >R R> drop ' size execute").unwrap(),
        "[ 82, 4 ]"
    );
}
