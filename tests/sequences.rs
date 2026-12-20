use kforth::{libraries::standard_module, repl::Session};

#[test]
fn sequences_are_opt_in_and_keep_their_nominal_type_across_prompts() {
    let mut s = Session::default();
    let lib = standard_module("sEQuences").expect("bundled sequences");
    s.run_with_libraries("", &[lib]).unwrap();
    assert!(s.submit("2 Ints").is_err());
    s.submit("use: Sequences").unwrap();
    s.submit(": add7 ( Ints -- Ints ) &mut 7 Ints.push ;")
        .unwrap();
    s.submit("2 Ints &mut 3 Ints.push add7").unwrap();
    assert_eq!(
        s.submit("&mut Ints.pop swap & len nip").unwrap(),
        "[ 7, 1 ]"
    );
    assert!(
        s.submit("see Ints.pop")
            .unwrap()
            .contains("&mut Sequences::Ints -- i32")
    );
    s.submit("sequence: Other i32 ;").unwrap();
    assert!(
        s.submit("1 Other add7")
            .unwrap_err()
            .contains("expected Sequences::Ints")
    );
}

#[test]
fn loans_bounds_and_nested_owners_survive_rejected_attempts() {
    let mut s = Session::default();
    s.submit("record: TextBox ( text String ) ; record: Label ( id i32 name TextBox ) ;")
        .unwrap();
    s.submit("sequence: Labels Label ;").unwrap();
    s.submit(": insert ( Labels Label -- Labels ) >r &mut r> Labels.push ;")
        .unwrap();
    let saved = s
        .submit("99 1 Labels 7 \"é🙂\" string TextBox Label insert")
        .unwrap();
    for (bad, reason) in [
        ("dup", "owned Labels"),
        ("clone", "clone"),
        (">r r@", "owned Labels"),
        ("& 0 Labels.at", "copyable"),
        ("&mut 9 Labels.push", "expected Label"),
        ("& Labels.pop", "expected &mut Labels"),
        ("& >r &mut Labels.pop", "already borrowed"),
        ("&mut >r & len", "mutably borrowed"),
        ("& >r drop", "borrowed Labels"),
        ("&mut 8 \"z\" string TextBox Label Labels.push", "full"),
        ("&mut Labels.pop drop 1 0 /", "division by zero"),
        ("&mut Labels.pop drop &mut Labels.pop", "empty"),
    ] {
        let err = s.submit(bad).unwrap_err();
        assert!(err.contains(reason), "{bad}: {err}");
        assert_eq!(s.submit(".s").unwrap(), saved);
    }
    assert_eq!(
        s.submit("&mut Labels.pop Label.name TextBox.text swap & len nip")
            .unwrap(),
        r#"[ 99, String("é🙂"), 0 ]"#
    );
}

#[test]
fn integer_access_and_recovery() {
    let mut s = Session::default();
    s.submit("sequence: Numbers i32 ;").unwrap();
    for invalid in ["-1 Numbers", "1025 Numbers", "2147483647 Numbers"] {
        assert!(s.submit(invalid).unwrap_err().contains("capacity"));
    }
    s.submit("0 Numbers & Numbers.capacity nip 2 Numbers")
        .unwrap();
    assert!(s.submit("&mut Numbers.pop").unwrap_err().contains("empty"));
    s.submit("&mut -2 Numbers.push").unwrap();
    for i in [-1, 1, 2, i32::MAX] {
        assert!(
            s.submit(&format!("& {i} Numbers.at"))
                .unwrap_err()
                .contains("index")
        );
    }
    assert_eq!(
        s.submit("& 0 Numbers.at swap &mut Numbers.pop nip")
            .unwrap(),
        "[ 0, -2, -2 ]"
    );
}

#[test]
fn snapshots_count_reserved_slots_and_nested_resources() {
    let mut s = Session::default();
    s.submit("sequence: N i32 ;").unwrap();
    s.submit(&"1024 N ".repeat(15)).unwrap();
    assert!(
        s.submit("1024 N")
            .unwrap_err()
            .contains("retained sequence")
    );
    s.submit("clear").unwrap();
    assert!(
        s.submit(&"1024 N drop ".repeat(64))
            .unwrap_err()
            .contains("sequence work")
    );
    s.submit("record: Payload ( data Buffer ) ; sequence: Packets Payload ;")
        .unwrap();
    s.submit("3 Packets &mut 1048576 buffer Payload Packets.push &mut 1048576 buffer Payload Packets.push").unwrap();
    assert!(
        s.submit("&mut 1 buffer Payload Packets.push")
            .unwrap_err()
            .contains("retained buffers")
    );
    assert_eq!(
        s.submit("&mut Packets.pop Payload.data & len nip swap & len nip")
            .unwrap(),
        "[ 1048576, 1 ]"
    );
}

#[test]
fn unsupported_escapes_and_element_mismatches_are_rejected() {
    let mut s = Session::default();
    s.submit("sequence: N i32 ;").unwrap();
    for bad in [
        "sequence: Nested N ;",
        "record: Wrap ( field N ) ;",
        "sequence: Bad Missing ;",
        "export : leak ( N -- i32 ) & len nip ;",
        ": size ( N -- i32 ) & len nip ; 1 N ' size spawn join",
        "1 N &mut \"hi\" string N.push",
        "1 N &mut 4 N.push &mut 0 N.at",
    ] {
        assert!(s.submit(bad).is_err(), "{bad}");
    }
    assert_eq!(s.submit(".s").unwrap(), "[ ]");
}

#[test]
fn nested_records_charge_the_whole_value_and_release_only_live_slots() {
    let mut s = Session::default();
    s.run(include_str!("fixtures/sequence-work.kf")).unwrap();
    s.submit("clear").unwrap();
    // Nested weighs five. Reserving two slots and pushing twice costs 21.
    assert_eq!(s.submit("3120 leaves").unwrap(), "[ 0 ]");
    assert!(
        s.submit("3121 leaves")
            .unwrap_err()
            .contains("sequence work")
    );
    assert_eq!(s.submit("popped").unwrap(), "[ 0, 24 ]");
}

#[test]
fn retained_string_bytes_include_the_live_prefix() {
    let mut s = Session::default();
    s.submit("sequence: Names String ;").unwrap();
    s.submit(&format!(
        ": add-name ( Names -- Names ) &mut \"{}\" string Names.push ;",
        "a".repeat(4096)
    ))
    .unwrap();
    s.submit(&format!("257 Names {}", "add-name ".repeat(256)))
        .unwrap();
    let err = s.submit("add-name").unwrap_err();
    assert!(err.contains("stack text exceeds 1 MiB"), "{err}");
    assert_eq!(
        s.submit("&mut Names.pop drop add-name & len nip").unwrap(),
        "[ 256 ]"
    );
}

#[test]
fn name_conflicts_identify_the_sequence() {
    let mut s = Session::default();
    s.submit("sequence: N i32 ;").unwrap();
    for (bad, reason) in [
        (
            "sequence: n String ;",
            "duplicate or reserved sequence type",
        ),
        (
            ": N.pop ( -- i32 ) 1 ;",
            "conflicts with a sequence operation",
        ),
    ] {
        let err = s.submit(bad).unwrap_err();
        assert!(err.contains(reason), "{err}");
    }
}
