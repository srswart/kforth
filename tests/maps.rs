use kforth::{libraries::standard_module, repl::Session};

#[test]
fn maps_are_opt_in_nominal_and_inspectable() {
    let mut s = Session::default();
    s.run_with_libraries("", &[standard_module("mApS").unwrap()])
        .unwrap();
    assert!(s.submit("1 IntMap").is_err());
    s.submit("use: Maps").unwrap();
    s.submit(": first ( IntMap -- String ) & 0 IntMap.key-at nip ;")
        .unwrap();
    assert_eq!(
        s.submit(r#""a" string 0 one-entry first"#).unwrap(),
        r#"[ String("a") ]"#
    );
    assert!(
        s.submit("see IntMap.put")
            .unwrap()
            .contains("&mut Maps::IntMap String i32 --")
    );
    assert!(s.submit("see StringMap.get").is_err());
    s.submit("map: Other i32 ;").unwrap();
    assert!(
        s.submit("1 Other first")
            .unwrap_err()
            .contains("expected Maps::IntMap")
    );
    assert!(s.submit("1 Other &mut 1 Other.push").is_err());
    assert!(
        s.submit("sequence: S i32 ; 1 S & \"a\" string S.has?")
            .is_err()
    );
}

#[test]
fn byte_exact_keys_distinguish_zero_from_a_miss() {
    let mut s = Session::default();
    s.submit("map: Scores i32 ;").unwrap();
    s.submit(r#"5 Scores &mut "é" string 0 Scores.put &mut "é" string 2 Scores.put
                &mut "" string 3 Scores.put &mut "A" string 4 Scores.put &mut "a" string 5 Scores.put"#).unwrap();
    for (key, n) in [("é", 0), ("e\u{301}", 2), ("", 3), ("A", 4), ("a", 5)] {
        assert_eq!(
            s.submit(&format!("& \"{key}\" string Scores.has?"))
                .unwrap(),
            "[ Scores(5/5), -1 ]"
        );
        assert_eq!(
            s.submit(&format!("drop & \"{key}\" string Scores.get"))
                .unwrap(),
            format!("[ Scores(5/5), {n} ]")
        );
        s.submit("drop").unwrap();
    }
    assert_eq!(
        s.submit(r#"& "z" string Scores.has?"#).unwrap(),
        "[ Scores(5/5), 0 ]"
    );
    s.submit("drop").unwrap();
    for op in ["get", "remove"] {
        let loan = if op == "get" { "&" } else { "&mut" };
        assert!(
            s.submit(&format!("{loan} \"z\" string Scores.{op}"))
                .unwrap_err()
                .contains("missing")
        );
    }
    assert_eq!(s.submit("& len nip").unwrap(), "[ 5 ]");
}

#[test]
fn replacement_does_not_move_a_key_and_reinsertion_appends() {
    let mut s = Session::default();
    s.submit(r#"map: M i32 ; 2 M &mut "a" string 1 M.put &mut "b" string 2 M.put"#)
        .unwrap();
    s.submit(r#"&mut "a" string 3 M.put"#).unwrap();
    for (bad, reason) in [
        (r#"&mut "c" string 5 M.put"#, "full"),
        ("& -1 M.key-at", "index"),
        ("& 2 M.key-at", "index"),
        (r#"&mut "a" string 0 M.put 1 0 /"#, "division by zero"),
        (
            r#"& >r &mut "a" string 6 M.put r> drop"#,
            "already borrowed",
        ),
        (r#"&mut >r & "a" string M.get r> drop"#, "mutably borrowed"),
        (r#"&mut "x" string & >r 1 M.put r> drop"#, "borrowed"),
    ] {
        let e = s.submit(bad).unwrap_err();
        assert!(e.contains(reason), "{bad}: {e}");
        assert_eq!(s.submit(".s").unwrap(), "[ M(2/2) ]");
    }
    assert_eq!(
        s.submit(r#"& 0 M.key-at &mut "!" push"#).unwrap(),
        r#"[ M(2/2), String("a!") ]"#
    );
    assert_eq!(
        s.submit(r#"drop &mut "a" string M.remove"#).unwrap(),
        "[ M(1/2), 3 ]"
    );
    s.submit(r#"drop &mut "a" string 4 M.put"#).unwrap();
    assert_eq!(
        s.submit("& 0 M.key-at swap & 1 M.key-at").unwrap(),
        r#"[ String("b"), M(2/2), String("a") ]"#
    );
}

#[test]
fn a_removed_record_is_the_only_owner_even_after_rollback() {
    let mut s = Session::default();
    s.submit("record: TextBox ( s String ) ; record: Label ( id i32 name TextBox ) ; map: Labels Label ;").unwrap();
    let saved = s
        .submit(
            r#"1 Labels &mut "k" string 1 "old" string TextBox Label Labels.put
                     &mut "k" string 2 "é🙂" string TextBox Label Labels.put"#,
        )
        .unwrap();
    for (bad, reason) in [
        ("dup", "owned Labels"),
        ("clone", "clone"),
        (r#"& "k" string Labels.get"#, "copyable"),
        (r#"&mut "k" string 7 Labels.put"#, "expected Label"),
        (
            r#"&mut 1 2 "abc" string TextBox Label Labels.put"#,
            "expected String",
        ),
        (
            r#"&mut "k" string Labels.remove drop &mut "k" string Labels.remove"#,
            "missing",
        ),
    ] {
        let e = s.submit(bad).unwrap_err();
        assert!(e.contains(reason), "{bad}: {e}");
        assert_eq!(s.submit(".s").unwrap(), saved);
    }
    assert_eq!(
        s.submit(r#"&mut "k" string Labels.remove nip Label.name TextBox.s"#)
            .unwrap(),
        r#"[ String("é🙂") ]"#
    );
}

#[test]
fn keys_capacity_work_and_payloads_are_bounded() {
    let mut s = Session::default();
    s.submit("map: M i32 ;").unwrap();
    for bad in [
        "-1 M",
        "1025 M",
        "0 M &mut \"x\" string 0 M.put",
        "map: Nested M ;",
        "record: Wrapped ( m M ) ;",
        "export : leak ( M -- i32 ) & len nip ;",
    ] {
        assert!(s.submit(bad).is_err(), "{bad}");
    }
    let key = "é".repeat(512);
    s.submit(&format!("1 M &mut \"{key}\" string 9 M.put"))
        .unwrap();
    assert!(
        s.submit(&format!("& \"{key}!\" string M.get"))
            .unwrap_err()
            .contains("key")
    );
    assert_eq!(s.submit("& 0 M.key-at & len nip nip").unwrap(), "[ 1024 ]");
    s.submit("clear").unwrap();
    s.submit(&"1024 M ".repeat(7)).unwrap();
    assert!(
        s.submit("1024 M")
            .unwrap_err()
            .contains("retained sequence")
    );
    s.submit("clear").unwrap();
    s.submit("record: Parcel ( b Buffer ) ; map: Parcels Parcel ;")
        .unwrap();
    s.submit(r#"3 Parcels &mut "a" string 1048576 buffer Parcel Parcels.put &mut "b" string 1048576 buffer Parcel Parcels.put"#).unwrap();
    assert!(
        s.submit(r#"&mut "c" string 1 buffer Parcel Parcels.put"#)
            .unwrap_err()
            .contains("retained buffers")
    );
    assert_eq!(
        s.submit(r#"&mut "b" string Parcels.remove Parcel.b & len nip nip"#)
            .unwrap(),
        "[ 1048576 ]"
    );
}

#[test]
fn byte_scan_boundary_and_recovery_match_the_hosts() {
    let mut s = Session::default();
    s.run(include_str!("fixtures/map-work.kf")).unwrap();
    s.submit("clear").unwrap();
    assert_eq!(s.submit("2978 scans").unwrap(), "[ 0 ]");
    assert!(
        s.submit("2979 scans")
            .unwrap_err()
            .contains("sequence work")
    );
    assert_eq!(s.submit("rescued").unwrap(), "[ 0, 24 ]");
}

#[test]
fn retained_text_counts_both_halves_of_each_entry() {
    let mut s = Session::default();
    s.submit("sequence: Names String ; map: Messages String ;")
        .unwrap();
    s.submit(&format!(
        ": page ( -- String ) \"{}\" string ;",
        "x".repeat(4096)
    ))
    .unwrap();
    s.submit(&format!(
        "255 Names {}",
        "&mut page Names.push ".repeat(255)
    ))
    .unwrap();
    s.submit("1 Messages").unwrap();
    let err = s
        .submit(r#"&mut "a" string page Messages.put"#)
        .unwrap_err();
    assert!(err.contains("stack text exceeds 1 MiB"), "{err}");
    s.submit(r#"&mut "" string page Messages.put"#).unwrap();
    assert_eq!(
        s.submit(r#"&mut "" string Messages.remove & len nip nip nip"#)
            .unwrap(),
        "[ 4096 ]"
    );
}

#[test]
fn long_queries_can_hit_text_or_sequence_work_first() {
    let mut s = Session::default();
    let key = "é".repeat(512);
    s.submit("map: M i32 ;").unwrap();
    s.submit(&format!(
        r#": table ( -- M ) 1 M &mut "{key}" string 0 M.put ;"#
    ))
    .unwrap();
    for (word, query, limit, reason) in [
        (
            "rebuilt",
            format!(r#"& "{key}" string M.has?"#),
            2047,
            "text budget",
        ),
        (
            "copied",
            "& 0 M.key-at >r & r> M.has?".into(),
            3449,
            "sequence work",
        ),
    ] {
        s.submit(&format!(": {word} ( i32 -- i32 ) >r table r> begin dup 0> while >r {query} drop r> 1- repeat nip ;")).unwrap();
        assert_eq!(s.submit(&format!("{limit} {word}")).unwrap(), "[ 0 ]");
        let error = s.submit(&format!("{} {word}", limit + 1)).unwrap_err();
        assert!(error.contains(reason), "{error}");
        assert_eq!(s.submit("drop").unwrap(), "[ ]");
    }
}
