use kforth::{check, libraries, repl::Session};

#[test]
fn standard_map_example_checks_every_outcome() {
    let source = libraries::assemble(
        include_str!("../docs/learning/options.kf"),
        &[libraries::standard_module("maps").unwrap()],
    )
    .unwrap();
    let module = check(&source).unwrap();
    let result = module.run_tests().unwrap();
    assert_eq!(result.passed, 10);
    assert!(result.failures.is_empty());
}

#[test]
fn generic_binding_agrees_across_plain_and_optional_parameters() {
    let mut s = Session::default();
    s.submit("generic: value-or ( T ?T -- T ) MATCH WHEN ?T.Some nip WHEN ?T.None ENDMATCH ;")
        .unwrap();
    assert_eq!(s.submit("17 0 some value-or").unwrap(), "[ 0 ]");
    assert!(
        s.submit(r#"23 "x" string some value-or"#)
            .unwrap_err()
            .contains("expected i32, found String")
    );
    assert!(
        s.submit("23 0 value-or")
            .unwrap_err()
            .contains("expected ?T")
    );
    assert_eq!(
        s.submit(r#""backup" string "" string some value-or & len nip"#)
            .unwrap(),
        "[ 0, 0 ]"
    );
    s.submit(": ?string ( -- i32 ) 5 ;").unwrap();
    assert_eq!(s.submit("?STRING").unwrap(), "[ 0, 0, 5 ]");
}

#[test]
fn optional_match_checks_ownership_exhaustiveness_and_rollback() {
    let mut s = Session::default();
    assert_eq!(
        s.submit(r#""x" string some"#).unwrap(),
        r#"[ ?String.Some("x") ]"#
    );
    for (program, diagnostic) in [
        ("dup", "owned ?String"),
        (
            "& >r MATCH WHEN None 0 WHEN Some & len nip ENDMATCH",
            "borrowed ?String",
        ),
        ("MATCH WHEN Some drop ENDMATCH", "missing WHEN for None"),
        (
            "MATCH WHEN Some drop WHEN some drop WHEN None ENDMATCH",
            "duplicate WHEN",
        ),
        (
            "MATCH WHEN ?i32.Some drop WHEN ?i32.None ENDMATCH",
            "expected ?i32",
        ),
    ] {
        assert!(
            s.submit(program).unwrap_err().contains(diagnostic),
            "{program}: {diagnostic}"
        );
    }
    assert_eq!(
        s.submit("MATCH WHEN Some & len nip WHEN None -1 ENDMATCH")
            .unwrap(),
        "[ 1 ]"
    );
    assert!(s.submit(r#""x" string & some"#).is_err());
    assert!(check("generic: missing ( ?T -- ?U ) drop ?U.None ;").is_err());
    assert!(check(": leak ( -- ) ?T.None drop ;").is_err());
    assert!(check("generic: leak ( T -- ) ?U.None drop drop ;").is_err());
}

#[test]
fn options_keep_nominal_identity_and_count_nested_collection_reservations() {
    let mut s = Session::default();
    s.submit("module: M pub record: Pair ( a i32 b i32 ) ; ;module use: M")
        .unwrap();
    s.submit("generic: wrap ( T -- ?T ) ?T.Some ;").unwrap();
    assert_eq!(
        s.submit("1 2 M::Pair wrap dup drop").unwrap(),
        "[ ?M::Pair.Some(M::Pair(1, 2)) ]"
    );
    assert_eq!(
        s.submit("drop ?M::Pair.None wrap").unwrap(),
        "[ ??M::Pair.Some(?M::Pair.None) ]"
    );
    s.submit("clear").unwrap();
    s.submit("sequence: S String ;").unwrap();
    for _ in 0..15 {
        s.submit("1024 S wrap").unwrap();
    }
    assert!(
        s.submit("1024 S wrap")
            .unwrap_err()
            .contains("retained sequence capacity")
    );
}

#[test]
fn map_find_only_copies_copyable_elements() {
    let mut s = Session::default();
    s.submit("map: M String ;").unwrap();
    assert!(
        s.submit(r#"1 M & "k" string M.find"#)
            .unwrap_err()
            .contains("requires a copyable value")
    );
    assert!(s.submit("see M.find").is_err());
}

#[test]
fn nested_options_survive_aggregate_storage_and_cleanup() {
    let suite = check(include_str!("options/aggregates.kf"))
        .unwrap()
        .run_tests()
        .unwrap();
    assert_eq!(suite.passed, 7);
    assert!(suite.failures.is_empty());
}
