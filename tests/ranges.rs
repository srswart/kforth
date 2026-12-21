use kforth::{libraries::standard_module, repl::Session};

fn project() -> Session {
    let mut session = Session::default();
    let libs =
        ["Text", "bYtEs"].map(|name| standard_module(name).expect("missing standard module"));
    session
        .run_with_libraries("use: Text use: Bytes", &libs)
        .unwrap();
    session
}

#[test]
fn prefixes_are_independent_owners_at_every_utf8_boundary() {
    for text in ["", "é!", "字🙂a", "e\u{301}"] {
        let mut s = project();
        let original = s.submit(&format!("99 \"{text}\" string")).unwrap();
        for end in (-1..=text.len() as i32 + 1).chain([i32::MIN, i32::MAX]) {
            let command = format!("{end} prefix PrefixResult.*");
            if let Some(part) = text.get(..end as usize) {
                assert_eq!(
                    s.submit(&command).unwrap(),
                    format!("[ 99, String({text:?}), String({part:?}) ]")
                );
                s.submit("&mut \"?\" push drop").unwrap();
            } else {
                assert!(s.submit(&command).unwrap_err().contains("UTF-8 prefix"));
            }
            assert_eq!(s.submit(".s").unwrap(), original);
        }
        s.submit("&mut \"!\" push").unwrap();
    }
}

#[test]
fn prefix_charges_only_the_bytes_copied_even_if_immediately_dropped() {
    let mut s = project();
    // Literal + owner + 1022 full copies use exactly 4 MiB. A short copy
    // can run twice as often, and a failed attempt preserves the old result.
    let text = "a".repeat(4096);
    s.submit(&format!(
        r#": copies ( i32 i32 -- i32 )
            >r >r "{text}" string
            begin r@ 0> while
                r> 1- r@ swap >r prefix PrefixResult.source
            repeat r> r> 2drop & len nip ;"#
    ))
    .unwrap();
    assert_eq!(s.submit("1022 4096 copies").unwrap(), "[ 4096 ]");
    assert!(
        s.submit("1023 4096 copies")
            .unwrap_err()
            .contains("text budget")
    );
    assert_eq!(s.submit("2044 2048 copies").unwrap(), "[ 4096, 4096 ]");
}

#[test]
fn copy_checks_both_intervals_before_writing_and_releases_both_loans() {
    let mut s = project();
    let owners = s
        .submit("99 3 buffer &mut 0 195 b! &mut 1 169 b! &mut 2 255 b! 3 buffer &mut 0 7 b!")
        .unwrap();
    for range in [
        "-1 0 0",
        "0 -1 1",
        "0 0 -1",
        "3 0 1",
        "0 3 1",
        "4 0 0",
        "0 4 0",
        "1 0 3",
        "0 1 3",
        "1 1 2147483647",
        "2147483647 0 2",
        "0 2147483647 2",
    ] {
        let err = s
            .submit(&format!("65 emit {range} copy-range"))
            .unwrap_err();
        assert!(err.contains("buffer range"), "{range}: {err}");
        assert!(s.take_output().is_empty());
        assert_eq!(s.submit(".s").unwrap(), owners);
        assert!(s.submit("& 0 b@").unwrap().ends_with(", 7 ]"));
        s.submit("drop").unwrap();
    }
    for conflict in ["& >r", "&mut >r", "swap & >r swap"] {
        assert!(
            s.submit(&format!("{conflict} 0 0 1 copy-range r> drop"))
                .unwrap_err()
                .contains("borrowed Buffer")
        );
        assert_eq!(s.submit(".s").unwrap(), owners);
    }
    s.submit("3 3 0 copy-range CopyResult.*").unwrap();
    s.submit("1 1 2 copy-range CopyResult.*").unwrap();
    assert_eq!(
        s.submit("& 0 b@ swap & 1 b@ swap & 2 b@ nip >r >r >r & 0 b@ nip r> r> r>")
            .unwrap(),
        "[ 99, 195, 7, 169, 255 ]"
    );
    assert_eq!(
        s.submit("0 buffer 0 0 slice CopyResult.* 2drop").unwrap(),
        "[ 99, 195, 7, 169, 255 ]"
    );
}

#[test]
fn primitives_require_distinct_owners_and_correct_loan_modes() {
    for (op, why) in [
        ("1 buffer & >r &mut", "already borrowed"),
        ("1 buffer &mut >r &", "mutably borrowed"),
        (
            "1 buffer & 1 buffer & rot swap 0 0 1 bcopy",
            "expected &mut Buffer",
        ),
        (
            "1 buffer &mut 1 buffer &mut rot swap 0 0 1 bcopy",
            "expected &Buffer",
        ),
        (
            "1 buffer &mut 256 buffer & rot swap 0 bspan",
            "expected &Buffer",
        ),
        (
            "1 buffer & 256 buffer &mut rot swap 0 bspan",
            "expected &Buffer",
        ),
        ("\"é\" string &mut 2 utf8-prefix", "expected &String"),
    ] {
        let e = Session::default().submit(op).unwrap_err();
        assert!(e.contains(why), "{op}: {e}");
    }
    let mut s = Session::default();
    s.submit("1 buffer & 1 buffer &mut rot swap 0 0 1 bcopy &mut 0 3 b! swap &mut 0 7 b!")
        .unwrap();
}

#[test]
fn full_buffer_copy_charges_the_count_and_detaches_only_nonempty_writes() {
    let mut s = project();
    s.submit("1048576 buffer: src 1048576 buffer: dst").unwrap();
    s.submit("src take-buffer &mut 0 13 b! src !").unwrap();
    let copy = "src take-buffer dst take-buffer 0 0 1048576 copy-range CopyResult.* dst ! src !";
    let spent = "1048576 buffer clone 2drop";
    assert!(
        s.submit(&format!("{spent} 1 buffer drop {copy}"))
            .unwrap_err()
            .contains("buffer work")
    );
    assert_eq!(
        s.submit("dst take-buffer & 0 b@ swap dst !").unwrap(),
        "[ 0 ]"
    );
    s.submit(&format!(
        "{spent} {spent} src take-buffer dst take-buffer 0 0 0 copy-range CopyResult.* dst ! src !"
    ))
    .unwrap();
    s.submit(&format!("{spent} {copy}")).unwrap();
    assert_eq!(
        s.submit("dst take-buffer & 0 b@ swap dst !").unwrap(),
        "[ 0, 13 ]"
    );
}

#[test]
fn raw_literals_and_utf8_copies_preserve_bytes_and_loan_checks() {
    let mut s = project();
    for text in ["", "a\0b", "é", r#"{"rolls":[7,4]}"#, r"a\b"] {
        let source = format!("r#\"{text}\"# string");
        for (i, b) in text.bytes().enumerate() {
            assert_eq!(
                s.submit(&format!("{source} & {i} utf8@ nip")).unwrap(),
                format!("[ {b} ]")
            );
            s.submit("drop").unwrap();
            assert_eq!(
                s.submit(&format!("{source} from-text & {i} b@ nip"))
                    .unwrap(),
                format!("[ {b} ]")
            );
            s.submit("drop").unwrap();
        }
    }
    for bad in ["r#\"line\nbreak\"#", "r#\"open\"", "r#\"text\"#dup"] {
        assert!(s.submit(bad).is_err());
    }
    assert!(s.submit("\"x\" string &mut utf8-bytes").is_err());
    assert!(s.submit("\"x\" string & -1 utf8@").is_err());
}
