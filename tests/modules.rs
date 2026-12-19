use kforth::{check, repl::Session};

const DOUBLE: &str =
    "module: Double : factor ( -- i32 ) 2 ; pub : scale ( i32 -- i32 ) factor * ; ;module";
const TRIPLE: &str =
    "module: Triple : factor ( -- i32 ) 3 ; pub : scale ( i32 -- i32 ) factor * ; ;module";

#[test]
fn qualified_names_and_ambiguity_do_not_depend_on_order() {
    for (a, b) in [(DOUBLE, TRIPLE), (TRIPLE, DOUBLE)] {
        let mut s = Session::default();
        s.submit(&format!("{a} {b} use: DOUBLE use: Triple"))
            .unwrap();
        assert_eq!(
            s.submit("4 Double::scale 4 tRiPlE::SCALE").unwrap(),
            "[ 8, 12 ]"
        );
        for line in ["4 scale", "' SCALE", "see scale"] {
            let e = s.submit(line).unwrap_err();
            for needle in ["ambiguous", "Double::scale", "Triple::scale"] {
                assert!(e.contains(needle), "{e}");
            }
        }
        assert_eq!(s.submit(".s").unwrap(), "[ 8, 12 ]");
        assert!(!s.submit("words").unwrap().to_lowercase().contains("factor"));
        assert!(s.submit("see double::scale").unwrap().contains("factor *"));
    }
}

#[test]
fn all_lookup_paths_respect_private_names_and_explicit_imports() {
    for tail in [
        ": x ( -- i32 ) Double::factor ;",
        ": x ( -- i32 ) ' DOUBLE::Factor execute ;",
        "[ Double::factor ] constant x",
        "compiler: c ( -- i32 ) postpone Double::factor ;",
        "generic: x ( T -- i32 ) drop Double::factor ;",
        "7 make Double::factor x",
    ] {
        let e = check(&format!("{DOUBLE} use: double {tail}")).unwrap_err();
        assert!(e.message.contains("private"), "{tail} {e:?}");
    }
    let mut s = Session::default();
    s.submit(DOUBLE).unwrap();
    assert!(s.submit("4 Double::scale").unwrap_err().contains("use:"));
    s.submit("use: double").unwrap();
    assert!(s.submit("see Double::factor").is_err());
    assert!(s.submit("factor").is_err());
    assert!(s.submit("4 scale").unwrap().contains("8"));
    assert!(
        s.submit("4 ' double::scale")
            .unwrap()
            .contains("Double::scale")
    );
    s.submit(&format!("{TRIPLE} use: triple")).unwrap();
    assert_eq!(s.submit("execute").unwrap(), "[ 8, 8 ]");
}

#[test]
fn module_records_have_distinct_identities_and_private_fields_stay_private() {
    let mut s = Session::default();
    s.submit("module: A pub record: P ( x i32 ) ; record: Hidden ( n i32 ) ; pub : read ( P -- i32 ) P.x ; ;module").unwrap();
    s.submit("module: B pub record: P ( x i32 ) ; ;module use: a use: b")
        .unwrap();
    assert_eq!(
        s.submit("3 A::P A::read 4 B::P B::P.x").unwrap(),
        "[ 3, 4 ]"
    );
    s.submit(": copy ( b::p -- B::P ) dup drop ;").unwrap();
    for (line, reason) in [
        ("3 B::P A::read", "expected A::P"),
        ("1 P", "ambiguous"),
        (": bad ( P -- ) drop ;", "ambiguous"),
        ("1 A::Hidden.x", "private"),
        (": bad ( A::Hidden -- ) drop ;", "private"),
    ] {
        let err = s.submit(line).unwrap_err();
        assert!(err.contains(reason), "{line}: {err}");
    }
    assert_eq!(s.submit("8 B::P copy B::P.*").unwrap(), "[ 3, 4, 8 ]");
}

#[test]
fn append_keeps_earlier_bindings_generic_helpers_and_root_words_stable() {
    let mut s = Session::default();
    s.submit(&format!(
        "{DOUBLE} use: Double : old ( i32 -- i32 ) scale ;"
    ))
    .unwrap();
    s.submit(&format!(
        "{TRIPLE} use: Triple : scale ( i32 -- i32 ) 5 * ;"
    ))
    .unwrap();
    assert_eq!(s.submit("4 old 4 scale").unwrap(), "[ 8, 20 ]");
    for (m, n) in [("Alpha", 1), ("Beta", 2)] {
        s.submit(&format!("module: {m} {n} constant step pub generic: alter ( T -- i32 ) drop step ; ;module use: {m}")).unwrap();
    }
    assert_eq!(
        s.submit("0 Alpha::alter 0 Beta::alter").unwrap(),
        "[ 8, 20, 1, 2 ]"
    );
    assert!(s.submit("see Alpha::alter").unwrap().contains("Checked"));
    assert!(s.submit("see Beta::alter").unwrap().contains("Checked"));
}

#[test]
fn boundaries_continuation_and_legacy_punctuation() {
    let mut s = Session::default();
    assert!(s.feed("module: M").unwrap().is_none());
    assert!(s.feed("pub : f? ( i32 -- i32 ) 1+ ;").unwrap().is_none());
    assert!(s.feed(";module").unwrap().is_some());
    s.submit("use: M").unwrap();
    assert_eq!(
        s.submit(": A.f? ( i32 -- i32 ) M::f? ; 3 a.F?").unwrap(),
        "[ 4 ]"
    );
    for (bad, why) in [
        ("module: m ;module", "duplicate"),
        ("module: N export : f ( -- ) ; ;module", "export"),
        ("module: X module: Y ;module ;module", "nested"),
        ("module: X : q ( -- ) 1 A.f? drop ; ;module", "unknown"),
        (
            "module: X pub : f ( -- ) ; : F ( -- ) ; ;module",
            "duplicate",
        ),
        ("module: X pub : f ( -- ) ;", ";module"),
        ("use: missing", "missing"),
    ] {
        let e = s.submit(bad).unwrap_err();
        assert!(e.contains(why), "{e}");
    }
    assert_eq!(s.submit("M::f?").unwrap(), "[ 5 ]");
    s.submit("reset").unwrap();
    assert!(s.submit("use: M").is_err());
}

#[test]
fn imported_punctuation_names_and_projections_inspect_like_calls() {
    let mut s = Session::default();
    s.submit("module: Words pub : x.y ( -- i32 ) 3 ; ;module use: Words")
        .unwrap();
    assert_eq!(s.submit("x.y").unwrap(), "[ 3 ]");
    assert!(s.submit("see X.Y").unwrap().contains("3 ;"));
    s.submit("module: Shapes pub record: X ( n i32 ) ; ;module use: Shapes")
        .unwrap();
    assert_eq!(s.submit("x.y 9 X X.n").unwrap(), "[ 3, 3, 9 ]");
    assert!(s.submit("see X.n").unwrap().contains("Shapes::X.n"));
    assert!(s.submit("see X.y").unwrap().contains("3 ;"));
}
