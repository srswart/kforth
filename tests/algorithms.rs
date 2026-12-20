use kforth::{
    check,
    libraries::{assemble, standard_module},
    repl::Session,
};

fn sequences() -> &'static str {
    standard_module("sequences").unwrap()
}

fn maps() -> &'static str {
    standard_module("maps").unwrap()
}

#[test]
fn fold_visits_in_order_uses_the_seed_and_preserves_the_prefix() {
    let mut s = Session::default();
    let source = include_str!("../examples/sequence-sum.kf");
    assert_eq!(
        s.run_with_libraries(source, &[sequences()]).unwrap(),
        "[ 8 ]"
    );
    assert_eq!(s.submit("empty order").unwrap(), "[ 8, 0, 368 ]");
    assert_eq!(s.submit("clear").unwrap(), "[ ]");
    s.submit("[ { - } ] make Sequences::fold-ints subtract")
        .unwrap();
    for (input, expected) in [
        ("99 3 7 int-pair 100 subtract", "[ 99, 90 ]"),
        ("99 0 Ints 123 subtract", "[ 99, 123 ]"),
        ("99 2147483647 1 int-pair sum", "[ 99, -2147483648 ]"),
        ("99 1 Ints &mut -4 Ints.push sum", "[ 99, -4 ]"),
    ] {
        s.submit("clear").unwrap();
        assert_eq!(s.submit(input).unwrap(), expected);
    }
}

#[test]
fn callback_effects_and_ownership_are_checked_before_running_any_iteration() {
    let mut s = Session::default();
    s.run_with_libraries("use: Sequences", &[sequences()])
        .unwrap();
    for (definition, why) in [
        ("[ { dup } ] make each-int wrong", "stack effect mismatch"),
        ("[ { 1+ } ] make fold-ints wrong", "stack effect mismatch"),
        (
            "[ { 2drop \"x\" string } ] make fold-ints wrong",
            "expected i32",
        ),
        (
            "[ { >r &mut r> Ints.push } ] make each-int wrong",
            "stack underflow",
        ),
        (
            ": push-one ( Ints i32 -- Ints ) >r &mut r> Ints.push ; [ { ' push-one execute } ] make each-int wrong",
            "stack underflow",
        ),
        ("[ { r> drop drop } ] make each-int wrong", "return stack"),
    ] {
        let text = format!("use: Sequences {definition}");
        let module = assemble(&text, &[sequences()]).unwrap();
        let error = check(&module).unwrap_err();
        assert!(error.message.contains(why), "{definition}: {error:?}");
        let err = s.submit(definition).unwrap_err();
        assert!(err.contains(why), "{err}");
        assert!(s.submit("see wrong").is_err());
    }
    s.submit("[ { drop } ] make each-int walk").unwrap();
    let before = s.submit("3 7 int-pair").unwrap();
    let err = s.submit("& >r walk r> drop").unwrap_err();
    assert!(err.contains("borrowed"), "{err}");
    assert_eq!(s.submit(".s").unwrap(), before);
    assert_eq!(s.submit("walk &mut Ints.pop nip").unwrap(), "[ 7 ]");
}

#[test]
fn callback_failure_restores_owner_cell_and_output_together() {
    let mut s = Session::default();
    s.run_with_libraries(include_str!("fixtures/algorithm-work.kf"), &[sequences()])
        .unwrap();
    assert_eq!(s.submit("clear").unwrap(), "[ ]");
    assert_eq!(s.submit("7 traverse").unwrap(), "[ 10 ]");
    assert_eq!(s.take_output(), "3 7 ");
    let before = s.submit("3 0 int-pair").unwrap();
    for bad in ["visit-all", "60 divide-all"] {
        assert!(s.submit(bad).unwrap_err().contains("division by zero"));
        assert_eq!(s.take_output(), "");
        assert_eq!(s.submit(".s").unwrap(), before);
    }
    assert_eq!(
        s.submit("sum current no-visits").unwrap(),
        "[ 10, 3, 7, 0 ]"
    );
    assert_eq!(s.take_output(), "");
}

#[test]
fn frequency_moves_tokens_preserves_order_and_distinguishes_utf8_bytes() {
    let mut s = Session::default();
    let source = include_str!("../examples/word-frequency.kf");
    let missing = s.run_with_libraries(source, &[maps()]).unwrap_err();
    assert!(missing.contains("missing module"), "{missing}");
    assert_eq!(
        s.run_with_libraries(source, &[maps(), sequences()])
            .unwrap(),
        "[ 2 ]"
    );
    assert_eq!(s.submit("tea first-count").unwrap(), "[ 2, 1, 2 ]");
    s.submit("clear").unwrap();
    assert_eq!(
        s.submit("0 Strings frequencies & len nip").unwrap(),
        "[ 0 ]"
    );
    s.submit(
        r#"4 Strings &mut "é" string Strings.push &mut "é" string Strings.push
        &mut "é" string Strings.push &mut "" string Strings.push frequencies"#,
    )
    .unwrap();
    assert_eq!(s.submit("& len").unwrap(), "[ 0, Maps::IntMap(3/4), 3 ]");
    s.submit("drop").unwrap();
    for (i, (key, n)) in [("é", 2), ("e\u{301}", 1), ("", 1)].into_iter().enumerate() {
        let stack = s.submit(&format!("& {i} IntMap.key-at")).unwrap();
        assert_eq!(stack, format!("[ 0, Maps::IntMap(3/4), String({key:?}) ]"));
        let count = s.submit(">r & r> IntMap.get").unwrap();
        assert_eq!(count, format!("[ 0, Maps::IntMap(3/4), {n} ]"));
        s.submit("drop").unwrap();
    }
}

#[test]
fn tally_replaces_at_capacity_preserves_order_and_rolls_back_errors() {
    let mut s = Session::default();
    s.run_with_libraries("use: Maps", &[maps()]).unwrap();
    let before = s
        .submit(r#"2 IntMap &mut "a" string 0 IntMap.put "b" string tally "a" string tally"#)
        .unwrap();
    for bad in [r#""c" string tally"#, r#""a" string tally 7 0 /"#] {
        assert!(s.submit(bad).is_err());
        assert_eq!(s.submit(".s").unwrap(), before);
    }
    assert_eq!(
        s.submit("& 0 IntMap.key-at").unwrap(),
        r#"[ Maps::IntMap(2/2), String("a") ]"#
    );
    assert_eq!(s.submit(">r & r> IntMap.get nip").unwrap(), "[ 1 ]");
}

#[test]
fn work_depends_on_distinct_keys_and_a_failed_table_is_discarded() {
    use std::fmt::Write;
    let mut s = Session::default();
    s.run_with_libraries(
        include_str!("../examples/word-frequency.kf"),
        &[sequences(), maps()],
    )
    .unwrap();
    s.submit("clear").unwrap();
    let repeated = format!(
        "1024 Strings {}frequencies & \"t\" string IntMap.get nip",
        "&mut \"t\" string Strings.push ".repeat(1024)
    );
    assert_eq!(s.submit(&repeated).unwrap(), "[ 1024 ]");
    // Two scans of each preceding key plus reservation, moves and insertion
    // give 2*n*n + 8*n + 3 units for distinct short keys, including the input.
    let distinct = |n| {
        let mut program = format!("{n} Strings ");
        for i in 0..n {
            write!(program, "&mut \"t{i}\" string Strings.push ").unwrap();
        }
        program.push_str("frequencies & len nip");
        program
    };
    assert_eq!(s.submit(&distinct(179)).unwrap(), "[ 1024, 179 ]");
    let error = s.submit(&distinct(180)).unwrap_err();
    assert!(error.contains("sequence work"), "{error}");
    assert_eq!(s.submit("tea").unwrap(), "[ 1024, 179, 1 ]");
}
