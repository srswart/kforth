use kforth::{
    backend::{Target, emit},
    check,
    repl::Session,
};

#[test]
fn checksums_consume_one_shared_loan_and_keep_the_owner() {
    let mut repl = Session::default();
    for line in include_str!("../examples/checksum.kf").lines() {
        repl.feed(line).unwrap();
    }
    assert_eq!(
        repl.feed("ascii empty accent reuse").unwrap().unwrap(),
        "[ -873187034, 0, 235179326, 9 ]"
    );
    let help = repl.feed("see CRC32").unwrap().unwrap();
    assert!(
        help.contains("&String -- i32") && help.contains("UTF-8"),
        "{help}"
    );
    repl.feed("clear").unwrap();
    let two = "\"abc\" string & swap & CRC32 >r swap len r> rot drop";
    assert_eq!(repl.feed(two).unwrap().unwrap(), "[ 3, 891568578 ]");
}

#[test]
fn invalid_inputs_cannot_change_the_stack_or_install_a_word() {
    let mut repl = Session::default();
    repl.feed("\"abc\" string").unwrap();
    for (line, reason) in [
        ("crc32", "&String"),
        ("&mut crc32", "&String"),
        ("&mut swap & crc32", "borrow"),
        ("& crc::Crc", "expected a word"),
        ("& crc32c", "unknown"),
        (": CRC32 ( -- ) ;", "reserved"),
        (include_str!("fixtures/bad-crc.kf"), "&String"),
        (
            ": hash ( -- i32 ) \"a\" string & crc32 nip ; define: t ( -- i32 ) param ; [ ' hash execute ] make t bad",
            "not allowed at compile time",
        ),
        ("hash", "unknown"),
    ] {
        let err = repl.feed(line).unwrap_err();
        assert!(err.contains(reason), "{line}: {err}");
    }
    assert_eq!(repl.feed("& len nip").unwrap().unwrap(), "[ 3 ]");
}

#[test]
fn repeated_reads_spend_the_text_budget() {
    let mut repl = Session::default();
    repl.feed(&format!("\"{}\" string", "a".repeat(8192)))
        .unwrap();
    let err = repl
        .feed("513 begin dup while >r & crc32 drop r> 1- repeat drop")
        .unwrap_err();
    assert!(err.contains("text budget"), "{err}");
    assert_eq!(repl.feed("& len nip").unwrap().unwrap(), "[ 8192 ]");
}

#[test]
fn only_emitted_checksum_calls_pull_in_the_locked_crate() {
    let helper = "define: h ( -- i32 ) param drop \"abc\" string & crc32 nip ;";
    let unused = check(&format!("{helper} : main ( -- i32 ) 1 ;"))
        .map(|m| emit(&m, Target::Native).unwrap())
        .unwrap();
    assert!(!unused.manifest.contains("crc"));
    let code = format!(
        "{helper} 0 make h private-hash export : probe ( -- i32 ) ' private-hash execute ; : main ( -- i32 ) probe ;"
    );
    let module = check(&code).unwrap();
    for target in [Target::Native, Target::Wasm, Target::Wasi] {
        let p = emit(&module, target).unwrap();
        assert!(!p.source.contains("mod image"));
        let spec = p
            .manifest
            .lines()
            .find(|s| s.starts_with("crc = "))
            .unwrap();
        assert!(include_str!("../Cargo.toml").lines().any(|s| s == spec));
        for name in ["crc", "crc-catalog"] {
            let workspace = include_str!("../Cargo.lock")
                .split("\n\n")
                .find(|s| s.contains(&format!("name = \"{name}\"")))
                .unwrap();
            assert!(p.lockfile.contains(workspace));
        }
    }
}
