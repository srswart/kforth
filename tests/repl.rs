use kforth::repl::Session;

#[test]
fn definitions_and_values_persist_without_replaying_effects() {
    let mut s = Session::default();
    assert_eq!(s.submit("3 4 +").unwrap(), "[ 7 ]");
    s.submit(": square ( i32 -- i32 ) dup * ;").unwrap();
    assert_eq!(s.submit("square").unwrap(), "[ 49 ]");
    s.submit("\"Hi\" string").unwrap();
    s.submit("&mut \"!\" push").unwrap();
    assert_eq!(s.submit("& len").unwrap(), r#"[ 49, String("Hi!"), 3 ]"#);
    assert!(s.submit("words").unwrap().contains("square"));
    assert!(s.submit("see square").unwrap().contains("dup *"));
    assert!(s.submit("see len").unwrap().contains("&String"));
    assert!(s.submit("help").unwrap().contains("reset"));
    s.submit("clear").unwrap();
    assert_eq!(s.submit("2 square").unwrap(), "[ 4 ]");
    s.submit("reset").unwrap();
    assert!(s.submit("square").is_err());
    assert_eq!(s.submit(".s").unwrap(), "[ ]");
}

#[test]
fn failures_preserve_dictionary_and_stack_and_point_into_this_input() {
    let mut s = Session::default();
    s.submit(": ok ( -- ) ; \"é\" string").unwrap();
    let e = s.submit("& swap drop").unwrap_err();
    assert!(e.contains("1:8: error") && e.contains("1:1: note"), "{e}");
    for bad in ["&", "dup", ": bad ( -- ) ; 5 +", "bad", ": ok ( -- ) ;"] {
        assert!(s.submit(bad).is_err(), "{bad}");
    }
    assert_eq!(s.submit(".s").unwrap(), r#"[ String("é") ]"#);
    let mut costly = String::from(": w0 ( -- ) ; ");
    for i in 1..24 {
        costly.push_str(&format!(": w{i} ( -- ) w{0} w{0} ; ", i - 1));
    }
    assert!(
        s.submit(&(costly + "&mut \"x\" push w23"))
            .unwrap_err()
            .contains("budget")
    );
    assert!(s.submit("w0").is_err());
    assert_eq!(s.submit("ok").unwrap(), r#"[ String("é") ]"#);
}

#[test]
fn continuation_is_syntax_aware_and_editor_runs_are_atomic() {
    let mut s = Session::default();
    assert_eq!(s.feed(": greet ( String -- String )").unwrap(), None);
    assert_eq!(s.feed("\";\" append").unwrap(), None);
    assert!(s.feed(";").unwrap().is_some());
    assert_eq!(
        s.submit("\"a\" string greet").unwrap(),
        r#"[ String("a;") ]"#
    );
    assert!(s.run("1 +").is_err());
    assert!(s.submit("see greet").is_ok());
    for _ in 0..2 {
        assert_eq!(
            s.run(include_str!("../examples/math.kf")).unwrap(),
            "[ 49 ]"
        );
    }
    assert_eq!(s.submit("2 square").unwrap(), "[ 49, 4 ]");
    assert!(s.submit("see greet").is_err());
}

#[test]
fn offsets_follow_the_current_input_across_crlf_and_utf8() {
    let mut s = Session::default();
    s.submit(": x ( -- ) \"🌃\" drop ;").unwrap();
    let e = s.submit("\"é\" string &\r\nswap drop").unwrap_err();
    assert!(e.contains("2:6: error") && e.contains("1:12: note"), "{e}");
    assert_eq!(s.feed(": x ( --").unwrap(), None);
    assert_eq!(s.feed("reset").unwrap().unwrap(), "Session reset");
    assert!(!s.continuing());
}

#[test]
fn limits_reject_candidates_and_allow_the_next_command() {
    let mut s = Session::default();
    s.submit("6").unwrap();
    let mut chain = String::from(": word0 ( -- ) ; ");
    for i in 1..66 {
        chain.push_str(&format!(": word{i} ( -- ) word{} ; ", i - 1));
    }
    let large = format!("\"{}\"", "x".repeat(60000));
    for (input, reason) in [
        (" ".repeat(65537), "input"),
        (
            format!(": foo ( -- ){};", " ".repeat(65536 - ": foo ( -- );".len())),
            "dictionary",
        ),
        ("1 ".repeat(1024), "stack"),
        (format!("{large} {}", "dup ".repeat(20)), "stack text"),
        (
            format!("{large} string {}", "clone drop ".repeat(75)),
            "text budget",
        ),
        (chain + "word65", "call depth"),
    ] {
        let err = s.submit(&input).unwrap_err();
        assert!(err.contains(reason), "{err}");
        assert_eq!(s.submit(".s").unwrap(), "[ 6 ]");
    }
    assert_eq!(s.submit("7 *").unwrap(), "[ 42 ]");
}

#[test]
fn image_edits_are_atomic_across_submissions() {
    let mut s = Session::default();
    let summary = "[ Image(256×256, RGBA8) ]";
    assert_eq!(
        s.run(": negative ( Image -- Image ) &mut invert ; sample")
            .unwrap(),
        summary
    );
    assert_eq!(s.submit("grayscale").unwrap(), summary);
    assert_eq!(
        s.submit("& 0 0 red").unwrap(),
        "[ Image(256×256, RGBA8), 77 ]"
    );
    assert_eq!(s.preview().unwrap().red(0, 0), Ok(77));
    s.submit("drop negative").unwrap();
    let saved = s.preview().unwrap().clone();
    assert_eq!(saved.red(0, 0), Ok(178));
    assert!(s.submit("dup").unwrap_err().contains("clone"));
    assert!(
        s.submit(": fresh ( -- i32 ) 1 ; &mut invert & -1 0 red")
            .unwrap_err()
            .contains("bounds")
    );
    assert!(s.submit("see fresh").is_err());
    assert!(s.run("sample & 256 0 red").is_err());
    assert_eq!(s.submit(".s").unwrap(), summary);
    assert_eq!(s.preview(), Some(&saved));
    s.submit("clone negative").unwrap();
    assert_eq!(s.preview().unwrap().red(0, 0), Ok(77));
    s.submit("drop").unwrap();
    assert_eq!(s.preview(), Some(&saved));
    s.run("42").unwrap();
    assert!(s.preview().is_none());
}

#[test]
fn host_pixels_stay_local_and_obey_session_boundaries() {
    let mut s = Session::default();
    s.push_image(2, 1, vec![1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
    assert!(Session::default().preview().is_none());
    assert_eq!(
        s.submit("&mut invert & width swap & height").unwrap(),
        "[ 2, Image(2×1, RGBA8), 1 ]"
    );
    for (w, h, len) in [(0, 1, 0), (usize::MAX, 1, 4), (1, 1, 3), (1025, 1, 4100)] {
        assert!(s.push_image(w, h, vec![0; len]).is_err());
    }
    s.feed(": foo ( -- )").unwrap();
    assert!(s.push_image(1, 1, vec![0; 4]).is_err());
    assert!(s.continuing());
    s.feed(";").unwrap();
    assert_eq!(
        s.preview().unwrap().pixels(),
        [254, 253, 252, 4, 250, 249, 248, 8]
    );
    s.submit("clear").unwrap();
    assert!(s.preview().is_none());
    s.submit(&"1 ".repeat(1024)).unwrap();
    assert!(s.push_image(1, 1, vec![0; 4]).is_err());
    s.run("sample").unwrap();
    s.submit("reset").unwrap();
    assert!(s.preview().is_none());
}

#[test]
fn retained_pixels_and_work_are_separate_limits() {
    let mut s = Session::default();
    s.push_image(1024, 1024, vec![100; 4 * 1024 * 1024])
        .unwrap();
    assert!(
        s.submit("&mut invert grayscale grayscale grayscale")
            .unwrap_err()
            .contains("work budget")
    );
    assert_eq!(s.preview().unwrap().red(0, 0), Ok(100));
    s.submit("&mut invert grayscale grayscale").unwrap();
    for _ in 0..3 {
        s.submit("clone").unwrap();
        assert!(s.push_image(1, 1, vec![0; 4]).is_err());
        assert!(
            s.submit(": fresh ( -- ) ; clone")
                .unwrap_err()
                .contains("8 MiB")
        );
        assert!(s.submit("see fresh").is_err());
        assert_eq!(s.stack().count(), 2);
        s.submit("drop").unwrap();
    }
}

#[test]
fn comments_and_mixed_case_survive_rechecking() {
    let mut s = Session::default();
    assert_eq!(
        s.feed("( a doc comment ) : Two-Times ( I32 -- i32 ) ( ;")
            .unwrap(),
        None
    );
    assert_eq!(
        s.feed("still ignored ) DUP + ; \\ foo").unwrap().unwrap(),
        "ok"
    );
    assert_eq!(s.words().next().unwrap().effect, "i32 -- i32");
    assert!(s.submit("SEE two-times").unwrap().contains("Two-Times"));
    assert_eq!(s.submit("5 TWO-TIMES \\ 3").unwrap(), "[ 10 ]");
    assert_eq!(s.submit(".S").unwrap(), "[ 10 ]");
    assert_eq!(s.feed("( comment").unwrap(), None);
    assert_eq!(s.feed("ReSeT").unwrap().unwrap(), "Session reset");
    assert!(s.submit("two-times").is_err());
    assert_eq!(s.run(": MAIN ( -- I32 ) 6 ; \\ note").unwrap(), "[ 6 ]");
    let err = s
        .submit("( é ) SAMPLE &MUT \\ ignore\r\nSWAP DROP")
        .unwrap_err();
    assert!(
        err.contains("2:6: error") && err.contains("1:14: note: exclusive"),
        "{err}"
    );
    assert_eq!(s.submit(".s").unwrap(), "[ 6 ]");
    assert!(s.run("( unfinished").unwrap_err().contains("comment"));
    assert_eq!(s.submit("7 +").unwrap(), "[ 13 ]");
}

#[test]
fn forth_stack_effects_and_underflow_leave_the_prefix_alone() {
    let mut s = Session::default();
    for (word, n, answer) in [
        ("over", 2, "[ 9, 1, 2, 1 ]"),
        ("ROT", 3, "[ 9, 2, 3, 1 ]"),
        ("-rot", 3, "[ 9, 3, 1, 2 ]"),
        ("nip", 2, "[ 9, 2 ]"),
        ("tuck", 2, "[ 9, 2, 1, 2 ]"),
        ("2dup", 2, "[ 9, 1, 2, 1, 2 ]"),
        ("2drop", 2, "[ 9 ]"),
        ("2swap", 4, "[ 9, 3, 4, 1, 2 ]"),
        ("2over", 4, "[ 9, 1, 2, 3, 4, 1, 2 ]"),
    ] {
        let input = (1..=n).map(|v| format!("{v} ")).collect::<String>();
        assert_eq!(
            s.run(&format!("9 {input}{word}")).unwrap(),
            answer,
            "{word}"
        );
        let err = s.run(&format!("{}{word}", "1 ".repeat(n - 1))).unwrap_err();
        assert!(
            err.contains("underflow") && err.contains(&format!("need {n}")),
            "{err}"
        );
        assert_eq!(s.submit(".s").unwrap(), answer);
        assert!(s.submit(&format!("see {word}")).unwrap().contains("--"));
    }
    assert_eq!(
        s.run(r#""MiX" 2 2dup"#).unwrap(),
        r#"[ "MiX", 2, "MiX", 2 ]"#
    );
}

#[test]
fn depth_counts_live_stack_values_across_nested_calls() {
    let mut s = Session::default();
    assert_eq!(s.submit("DEPTH depth").unwrap(), "[ 0, 1 ]");
    s.submit(": level ( -- i32 ) depth ; : peek ( i32 -- i32 ) 9 level nip nip ;")
        .unwrap();
    assert_eq!(s.submit("8 peek").unwrap(), "[ 0, 1, 4 ]");
    assert_eq!(s.submit("2drop level").unwrap(), "[ 0, 1 ]");
    assert_eq!(s.run("sample & depth -rot 2drop").unwrap(), "[ 2 ]");
}

#[test]
fn stack_words_copy_only_selected_values_and_drop_top_first() {
    let mut s = Session::default();
    assert_eq!(s.run("3 sample over 2drop").unwrap(), "[ 3 ]");
    assert_eq!(s.run("sample 3 tuck nip").unwrap(), "[ 3, 3 ]");
    assert_eq!(s.run("1 2 sample & 2over 2drop 2drop").unwrap(), "[ 1, 2 ]");
    assert_eq!(s.run("sample & 7 rot -rot drop 2drop").unwrap(), "[ ]");
    assert_eq!(s.run("sample & 1 2 2swap 2drop").unwrap(), "[ 1, 2 ]");
    assert_eq!(
        s.run("sample & swap nip &mut invert & 0 0 red nip")
            .unwrap(),
        "[ 0 ]"
    );
    for code in [
        "sample 3 over",
        "3 sample tuck",
        "1 sample 2dup",
        "sample 1 2 3 2over",
        r#""x" string 2 over"#,
        "sample & tuck",
        "sample &mut 7 over",
    ] {
        let e = s.run(code).unwrap_err();
        assert!(
            e.contains("cannot copy") && (e.contains("clone") || e.contains("reference")),
            "{code}: {e}"
        );
        assert_eq!(s.submit(".s").unwrap(), "[ 0 ]");
    }
    for code in [
        "sample & nip",
        "sample & swap 2drop",
        "sample & swap & 2drop",
    ] {
        let e = s.run(code).unwrap_err();
        assert!(e.contains("1:8: note: shared borrow"), "{code}: {e}");
    }
    s.run(&"1 ".repeat(1023)).unwrap();
    assert!(s.submit("2dup").unwrap_err().contains("1024"));
    assert_eq!(s.stack().count(), 1023);
}

#[test]
fn signed_arithmetic_wraps_and_preserves_operand_order() {
    let mut s = Session::default();
    for (expr, result) in [
        ("13 18 -", "-5"),
        ("2147483647 1+ -2147483648 1-", "-2147483648, 2147483647"),
        ("8 2+ -5 2-", "10, -7"),
        ("-9 negate -7 ABS", "9, 7"),
        (
            "-2147483648 negate -2147483648 abs",
            "-2147483648, -2147483648",
        ),
        ("1073741824 2* -7 2/ -7 2 /", "-2147483648, -4, -3"),
        ("-5 2 min -5 2 max", "-5, 2"),
        ("-17 5 /mod depth", "-2, -3, 3"),
        ("17 -5 / -17 -5 MOD", "-3, -2"),
        ("-2147483648 -1 /mod", "0, -2147483648"),
        ("50000 50000 1000 */", "2500000"),
        ("50000 50000 1001 */mod", "498, 2497502"),
        ("-2147483648 -2147483648 -1 */mod", "0, 0"),
    ] {
        assert_eq!(
            s.run(&format!("41 {expr}")).unwrap(),
            format!("[ 41, {result} ]"),
            "{expr}"
        );
    }
    assert_eq!(
        s.run(": split ( i32 -- i32 ) 5 /mod - ; -17 split")
            .unwrap(),
        "[ 1 ]"
    );
}

#[test]
fn integer_faults_discard_tentative_definitions_edits_and_results() {
    let mut s = Session::default();
    let before = s.submit("99 sample").unwrap();
    for expr in ["8 0 /", "3 0 mod", "1 0 /mod", "2 3 0 */", "1 2 0 */mod"] {
        let code = format!(": fresh ( -- ) ; &mut invert {expr}");
        assert!(s.submit(&code).unwrap_err().contains("division by zero"));
        assert_eq!(s.submit(".s").unwrap(), before);
        assert!(s.submit("see fresh").is_err());
    }
    assert_eq!(s.submit("& 0 0 red nip").unwrap(), "[ 99, 255 ]");
}

#[test]
fn comparisons_return_full_cell_flags_even_at_signed_boundaries() {
    let mut s = Session::default();
    for (name, less, equal, greater) in [
        ("=", 0, -1, 0),
        ("<>", -1, 0, -1),
        ("<", -1, 0, 0),
        (">", 0, 0, -1),
        ("<=", -1, -1, 0),
        (">=", 0, -1, -1),
    ] {
        for (a, flag) in [(i32::MIN, less), (0, equal), (i32::MAX, greater)] {
            for code in [format!("{a} 0 {name}"), format!("{a} 0{name}")] {
                assert_eq!(s.run(&code).unwrap(), format!("[ {flag} ]"), "{code}");
            }
        }
    }
    assert_eq!(s.run("-1 3 U< -1 3 U> -1 3 <").unwrap(), "[ 0, -1, -1 ]");
    assert_eq!(
        s.run("42 true AND 42 FALSE or 12 5 xor").unwrap(),
        "[ 42, 42, 9 ]"
    );
    assert_eq!(s.run("1 2 < 42 and 2 1 < 42 and").unwrap(), "[ 42, 0 ]");
    assert_eq!(
        s.run("5 5 8 within 8 5 8 within 5 5 5 within").unwrap(),
        "[ -1, 0, 0 ]"
    );
    assert_eq!(
        s.run("0 -2 2 within -1 -2 2 within -3 -2 2 within")
            .unwrap(),
        "[ -1, -1, 0 ]"
    );
}

#[test]
fn numeric_and_image_inversion_are_compatible_and_visible_once() {
    let mut s = Session::default();
    assert_eq!(
        s.run("5 INVERT sample &mut invert & 0 0 red nip").unwrap(),
        "[ -6, 0 ]"
    );
    assert_eq!(
        s.run("sample & 0 invert drop width nip").unwrap(),
        "[ 256 ]"
    );
    for bad in [
        "sample invert",
        "sample & invert",
        r#""hi" string &mut invert"#,
        "sample & 0=",
        "sample 1 =",
        r#""a" 1 and"#,
    ] {
        assert!(s.run(bad).unwrap_err().contains("expected"), "{bad}");
    }
    assert_eq!(s.words().filter(|w| w.name == "invert").count(), 1);
    let info = s.submit("see INVERT").unwrap();
    assert!(
        info.contains("&mut Image --") && info.contains("i32 -- i32"),
        "{info}"
    );
    assert_eq!(s.submit(".s").unwrap(), "[ 256 ]");
}

#[test]
fn bit_shifts_are_logical_bounded_and_atomic() {
    let mut s = Session::default();
    assert_eq!(
        s.run("-1 1 rshift 1 31 lshift -1 31 rshift -3 0 lshift")
            .unwrap(),
        "[ 2147483647, -2147483648, 1, -3 ]"
    );
    for code in ["-1 lshift", "32 rshift", "2147483647 lshift"] {
        assert!(
            s.submit(code).unwrap_err().contains("shift count"),
            "{code}"
        );
    }
    assert_eq!(
        s.submit("1 rshift").unwrap(),
        "[ 2147483647, -2147483648, 1, 2147483646 ]"
    );
}

#[test]
fn conditional_image_and_dictionary_changes_commit_together() {
    let mut s = Session::default();
    s.submit("sample").unwrap();
    s.submit("0 IF &mut invert THEN").unwrap();
    assert_eq!(s.preview().unwrap().red(0, 0), Ok(255));
    let err = s
        .submit(": temp ( -- ) ; 2 IF &mut invert 7 0 / drop THEN")
        .unwrap_err();
    assert!(err.contains("division by zero"), "{err}");
    assert!(s.submit("see temp").is_err());
    assert_eq!(s.preview().unwrap().red(0, 0), Ok(255));
    assert_eq!(
        s.submit("2 IF &mut invert THEN & 0 0 red nip").unwrap(),
        "[ 0 ]"
    );
    assert!(s.run(": main ( -- i32 ) 1 IF 1 0 / ELSE 2 THEN ;").is_err());
    assert_eq!(s.submit(".s").unwrap(), "[ 0 ]");
}

#[test]
fn guard_example_rejects_an_inverted_test_and_preserves_the_prior_program() {
    let code = std::fs::read_to_string("examples/guard.kf").unwrap();
    let mut s = Session::default();
    assert_eq!(s.run(&code).unwrap(), "[ 5 ]");
    assert_eq!(
        s.submit("0 share 4 share -5 share").unwrap(),
        "[ 5, 0, 25, -20 ]"
    );
    let reversed = code.replace("0=", "0<>");
    assert!(s.run(&reversed).unwrap_err().contains("division by zero"));
    assert_eq!(s.submit("4 share").unwrap(), "[ 5, 0, 25, -20, 25 ]");
}

#[test]
fn loop_budget_error_rolls_back_pixels_and_new_words() {
    let mut s = Session::default();
    s.submit("49 sample").unwrap();
    let error = s
        .submit(": temp ( -- i32 ) 5 ; &mut invert 20001 BEGIN dup 0> WHILE 1- REPEAT")
        .unwrap_err();
    assert!(error.contains("instruction budget"), "{error}");
    assert!(s.submit("see temp").is_err());
    assert_eq!(s.submit("& 0 0 red nip").unwrap(), "[ 49, 255 ]");
    assert_eq!(s.submit("+").unwrap(), "[ 304 ]");
}

#[test]
fn loop_example_preserves_the_prefix_and_rejects_a_missing_restore() {
    let code = std::fs::read_to_string("examples/loops.kf").unwrap();
    let mut s = Session::default();
    assert_eq!(s.run(&code).unwrap(), "[ 10 ]");
    assert_eq!(
        s.submit("77 0 sum-to 1 sum-to 4 sum-to").unwrap(),
        "[ 10, 77, 0, 1, 10 ]"
    );
    let broken = code.replace("drop R>", "drop");
    assert!(
        s.run(&broken)
            .unwrap_err()
            .contains("unbalanced return stack")
    );
    assert_eq!(s.submit("3 sum-to").unwrap(), "[ 10, 77, 0, 1, 10, 6 ]");
}

#[test]
fn only_committed_output_can_be_taken_and_only_once() {
    let mut s = Session::default();
    assert_eq!(s.submit("99 65 EmIt Cr").unwrap(), "[ 99 ]");
    assert_eq!(s.take_output(), "A\n");
    assert_eq!(s.take_output(), "");
    assert!(s.submit(": lost ( -- ) cr ; 65 emit 1 0 /").is_err());
    assert_eq!(s.take_output(), "");
    assert!(s.submit("see lost").is_err());
    assert_eq!(s.submit(".s").unwrap(), "[ 99 ]");
    assert_eq!(
        s.submit("-2147483648 . 0 . 2147483647 . cr").unwrap(),
        "[ 99 ]"
    );
    assert_eq!(s.take_output(), "-2147483648 0 2147483647 \n");
    s.submit("65 emit").unwrap();
    assert!(s.run(": main ( -- i32 ) 66 emit 1 0 / ;").is_err());
    assert_eq!(s.take_output(), "");
    assert_eq!(s.run(": main ( -- i32 ) 66 emit 7 ;").unwrap(), "[ 7 ]");
    assert_eq!(s.take_output(), "B");
    s.submit("cr").unwrap();
    assert_eq!(s.feed("BEGIN").unwrap(), None);
    assert_eq!(s.take_output(), "");
    s.feed("2 UNTIL").unwrap();
    assert_eq!(s.take_output(), "");
}

#[test]
fn output_limit_counts_utf8_bytes_and_includes_all_nested_writes() {
    let mut s = Session::default();
    s.submit(": stars ( i32 -- ) BEGIN dup 0> WHILE 128578 emit 1- REPEAT drop ;")
        .unwrap();
    s.submit("2048 stars").unwrap();
    assert_eq!(s.take_output(), "🙂".repeat(2048));
    for bad in ["2048 stars cr", "32 emit 2048 stars", "2047 stars 1234 ."] {
        assert!(
            s.submit(bad).unwrap_err().contains("output exceeds"),
            "{bad}"
        );
        assert!(s.take_output().is_empty());
    }
    s.submit("2047 stars 123 .").unwrap();
    assert_eq!(s.take_output().len(), 8192);
    for bad in [-1, 55296, 57343, 1114112] {
        assert!(
            s.submit(&format!("65 emit {bad} emit"))
                .unwrap_err()
                .contains("Unicode scalar")
        );
        assert_eq!(s.take_output(), "");
    }
    s.submit("0 emit 233 emit 1114111 emit").unwrap();
    assert_eq!(s.take_output(), "\0é\u{10ffff}");
    assert!(s.submit("65 emit").is_ok());
    assert!(s.submit(".s").is_ok());
    assert_eq!(s.take_output(), "");
}

#[test]
fn late_rejection_discards_tentative_output_and_edits() {
    let mut s = Session::default();
    s.submit("sample").unwrap();
    let input = format!(
        ": lost ( -- ) cr ; 65 emit &mut invert {}",
        "clone ".repeat(32)
    );
    assert!(s.submit(&input).unwrap_err().contains("8 MiB"));
    assert_eq!(s.take_output(), "");
    assert!(s.submit("see lost").is_err());
    assert_eq!(s.submit("& 0 0 red nip").unwrap(), "[ 255 ]");
}

#[test]
fn library_words_are_inspectable_persistent_and_never_replayed() {
    let mut s = Session::default();
    for _ in 0..2 {
        let info = s.submit("see SPACES").unwrap();
        assert!(
            info.contains("standard.kf")
                && info.contains(": spaces ( i32 -- )")
                && info.contains("BEGIN")
        );
        assert_eq!(
            s.words().filter(|w| w.name == "space" && !w.user).count(),
            1
        );
        assert_eq!(
            s.submit("99 65 emit 3 spaces 66 emit cr").unwrap(),
            "[ 99 ]"
        );
        assert_eq!(s.take_output(), "A   B\n");
        s.submit(": pad ( i32 -- ) 1+ spaces ;").unwrap();
        assert_eq!(s.take_output(), "");
        s.submit("-2147483648 spaces 0 spaces 0 pad space").unwrap();
        assert_eq!(s.take_output(), "  ");
        let error = s.submit(": SpAcE ( -- ) ;").unwrap_err();
        assert!(
            error.contains("input:1:3") && error.contains("standard library word"),
            "{error}"
        );
        assert_eq!(s.submit(".s").unwrap(), "[ 99 ]");
        assert_eq!(s.take_output(), "");
        s.submit("reset").unwrap();
        assert!(s.submit("see pad").is_err());
    }
    assert_eq!(s.run("1 spaces 42").unwrap(), "[ 42 ]");
    assert_eq!(s.take_output(), " ");
    assert!(
        s.run("65 emit 8192 spaces")
            .unwrap_err()
            .contains("output exceeds")
    );
    assert_eq!(s.take_output(), "");
    assert_eq!(s.submit(".s").unwrap(), "[ 42 ]");
}

#[test]
fn formatting_example_prints_exact_lines_and_keeps_its_result() {
    let mut s = Session::default();
    let source = std::fs::read_to_string("examples/format.kf").unwrap();
    assert_eq!(s.run(&source).unwrap(), "[ 7 ]");
    assert_eq!(s.take_output(), "A   B\nAB\n7 \n");
    for (n, expected) in [(-3, "AB\n"), (0, "AB\n"), (1, "A B\n"), (3, "A   B\n")] {
        assert_eq!(s.submit(&format!("{n} gap")).unwrap(), "[ 7 ]");
        assert_eq!(s.take_output(), expected);
    }
}

#[test]
fn pending_goals_are_transactional_and_commands_respect_words() {
    let mut s = Session::default();
    s.submit(": inc ( i32 -- i32 ) 1+ ; 6 ' inc").unwrap();
    assert!(
        s.feed("goal: g ( i32 -- i32 ) using: inc")
            .unwrap()
            .is_none()
    );
    s.feed("T{ 3 g -> 4 }T ;").unwrap().unwrap();
    assert!(s.submit("goals").unwrap().contains("open"));
    assert!(s.submit("g").is_err());
    assert!(s.submit("solve g").unwrap().contains("+ inc"));
    assert!(s.submit("see g").unwrap().contains("enumerate"));
    s.submit("goal: h ( i32 -- i32 ) using: dup T{ 1 h -> 4 }T ;")
        .unwrap();
    let stack = s.submit(".s").unwrap();
    assert!(s.submit("solve h").unwrap_err().contains("exhausted"));
    assert_eq!(s.submit(".s").unwrap(), stack);
    assert_eq!(s.submit("execute g").unwrap(), "[ 8 ]");
    s.submit(": goals ( -- i32 ) 2 ; : solve ( -- i32 ) 4 ;")
        .unwrap();
    assert_eq!(s.submit("goals").unwrap(), "[ 8, 2 ]");
    assert_eq!(s.submit("solve g").unwrap(), "[ 8, 2, 5 ]");
}

#[test]
fn a_prompt_law_and_a_second_goal_use_frozen_scope() {
    let mut s = Session::default();
    s.submit("goal: id ( i32 -- i32 ) using: dup drop ;")
        .unwrap();
    s.submit("law: same ( n i32 -- i32 ) n id n = ;").unwrap();
    assert!(s.submit("solve id").unwrap().contains("1 laws"));
    assert!(
        s.submit("goal: bad ( i32 -- i32 ) using: id T{ 1 bad -> 1 }T ;")
            .is_err()
    );
    s.submit("goal: double ( i32 -- i32 ) using: dup + T{ 3 double -> 6 }T ;")
        .unwrap();
    s.submit("solve double").unwrap();
    assert_eq!(s.submit("3 id double").unwrap(), "[ 6 ]");
}
