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

const STAGED: &str = include_str!("fixtures/staged.kf");

#[test]
fn staging_runs_once_on_an_isolated_integer_stack() {
    let m = check(STAGED).unwrap();
    let add = &m.words()[1].instructions;
    assert_eq!(add[0].op, Op::Integer(42));
    assert_eq!(add[1].op, Op::Add);
    assert_eq!(add.len(), 2);
    let mut s = Session::default();
    s.submit("100").unwrap();
    s.submit(STAGED).unwrap();
    assert_eq!(s.submit("1 answer").unwrap(), "[ 100, 43 ]");
    s.submit("clear").unwrap();
    s.submit(
        "define: literal ( -- i32 ) param ; 7 constant seven : times ( i32 -- i32 ) seven * ;",
    )
    .unwrap();
    assert_eq!(s.submit("[ 6 ' times execute ] make literal a [ 2147483647 1+ ] make literal b [ -17 5 / ] make literal c a b c").unwrap(),"[ 42, -2147483648, -3 ]");
    assert_eq!(
        s.submit("[ depth ] make literal stage-depth stage-depth")
            .unwrap(),
        "[ 42, -2147483648, -3, 0 ]"
    );
    assert!(s.feed("[ 6").unwrap().is_none());
    s.feed("7 * ] make literal product").unwrap().unwrap();
    assert!(s.submit("product").unwrap().ends_with(", 42 ]"));
}

#[test]
fn staged_failures_report_the_operation_and_expansion_without_publication() {
    let mut s = Session::default();
    s.submit("define: literal ( -- i32 ) param ; 9 variable n : loud ( -- i32 ) 65 emit 1 ; : hidden ( -- i32 ) loud ; : quiet ( -- i32 ) 3 ; : broken ( -- i32 ) 1 0 / ; 77").unwrap();
    for (body, reason) in [
        ("", "exactly one i32"),
        ("6 7", "exactly one i32"),
        ("' quiet", "exactly one i32"),
        ("1 +", "underflow"),
        ("1 0 /", "division by zero"),
        ("broken", "division by zero"),
        ("65 emit", "not allowed"),
        ("hidden", "not allowed"),
        ("0 IF hidden ELSE quiet THEN", "not allowed"),
        ("0 IF ' loud ELSE ' quiet THEN execute", "not allowed"),
        ("n @", "not allowed"),
        ("1 n ! 7", "not allowed"),
        ("1 buffer drop 1", "not allowed"),
        ("sample drop 1", "not allowed"),
        ("space 1", "not allowed"),
        ("BEGIN 0 UNTIL 1", "instruction budget"),
    ] {
        let err = s
            .submit(&format!(
                "1 make literal sibling [ {body} ] make literal rejected"
            ))
            .unwrap_err();
        assert!(
            err.contains(reason) && err.contains("generating `rejected`"),
            "{body}: {err}"
        );
        if body == "broken" {
            assert!(
                err.contains("dictionary:") && err.contains("at `/`") && err.contains("input:1:"),
                "{err}"
            );
        }
        assert!(s.take_output().is_empty());
        assert!(s.submit("see sibling").is_err());
        assert!(s.submit("see rejected").is_err());
    }
    assert_eq!(s.submit("n @").unwrap(), "[ 77, 9 ]");
    assert!(check(include_str!("fixtures/bad-stage.kf")).is_err());
}

#[test]
fn shared_stage_budget_includes_calls_and_committed_expansions() {
    let mut s = Session::default();
    s.submit("define: lit ( -- i32 ) param ; : count ( i32 -- i32 ) BEGIN 1- dup 0= UNTIL ;")
        .unwrap();
    s.submit("[ 600 count ] make lit a").unwrap();
    assert!(
        s.submit("[ 600 count ] make lit b")
            .unwrap_err()
            .contains("instruction budget")
    );
    assert!(s.submit("see b").is_err());
    assert_eq!(s.submit("[ 1 ] make lit c a c").unwrap(), "[ 0, 1 ]");
    let mut src = String::from("define: lit ( -- i32 ) param ; : f0 ( -- i32 ) 0 ; ");
    for i in 1..70 {
        src += &format!(": f{i} ( -- i32 ) f{} ; ", i - 1);
    }
    src += "[ f69 ] make lit deep";
    assert!(check(&src).unwrap_err().message.contains("call depth"));
}

#[test]
fn tentative_capture_and_budget_never_escape_a_failed_submission() {
    let mut s = Session::default();
    s.submit("define: lit ( -- i32 ) param ;").unwrap();
    assert!(s.submit("[ 5 ] make lit bad 1 0 /").is_err());
    assert_eq!(s.submit("[ 9 ] make lit good good").unwrap(), "[ 9 ]");
    assert_eq!(
        s.run("define: lit ( -- i32 ) param ;\n[ 4 ] make lit good good")
            .unwrap(),
        "[ 4 ]"
    );
}

#[test]
fn inspection_tracks_the_last_successful_origin_and_effect() {
    let mut s = Session::default();
    s.run(STAGED).unwrap();
    let words = s.submit("words").unwrap();
    assert!(words.contains("adder [template]") && words.contains("add-answer [generated]"));
    let detail = s.submit("see ADD-ANSWER").unwrap();
    for part in [
        "Generated",
        "add-answer ( i32 -- i32 )",
        "adder at 1:9",
        "Captured 42",
        "2:",
        "[ 6 7 * ] make adder add-answer",
    ] {
        assert!(detail.contains(part), "{detail}");
    }
    assert!(s.submit("2 make adder ADD-ANSWER").is_err());
    assert_eq!(s.submit("see add-answer").unwrap(), detail);
    assert!(s.submit("see adder").unwrap().contains("Template"));
    s.submit("clear").unwrap();
    assert_eq!(
        s.submit("1 ' add-answer").unwrap(),
        "[ 1, ' add-answer ( i32 -- i32 ) ]"
    );
    assert_eq!(s.submit("execute").unwrap(), "[ 43 ]");
}
