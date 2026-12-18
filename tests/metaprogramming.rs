use kforth::{check, checker::Op, repl::Session};

#[test]
fn computed_constants_publish_a_literal_and_share_the_staging_budget() {
    let code = include_str!("fixtures/computed.kf");
    let module = check(code).unwrap();
    let body = &module.words()[1].instructions;
    assert_eq!(body.len(), 1);
    assert_eq!(body[0].op, Op::Integer(42));
    let mut s = Session::default();
    assert_eq!(s.run(code).unwrap(), "[ 43 ]");
    assert_eq!(
        s.submit("[ depth ] constant d d answer").unwrap(),
        "[ 43, 0, 42 ]"
    );
    assert!(s.submit("see answer").unwrap().contains("six 7 *"));
    s.submit(": count ( i32 -- i32 ) begin 1- dup 0= until ; define: lit ( -- i32 ) param ;")
        .unwrap();
    s.submit("[ 600 count ] constant a").unwrap();
    assert!(
        s.submit("[ 600 count ] make lit b")
            .unwrap_err()
            .contains("budget")
    );
    assert_eq!(
        s.submit("[ a 3 + ] make lit b b").unwrap(),
        "[ 43, 0, 42, 3 ]"
    );
}

#[test]
fn computed_failures_are_located_and_atomic() {
    let mut s = Session::default();
    s.submit("77").unwrap();
    for (src, why) in [
        ("[ 1 2 ] constant bad", "exactly one"),
        ("[ 3 0 / ] constant bad", "division by zero"),
        ("[ 0 IF 65 emit THEN 3 ] constant bad", "not allowed"),
        ("[ later ] constant bad 2 constant later", "forward"),
        ("[ bad ] constant bad", "recursive"),
    ] {
        let e = s.submit(src).unwrap_err();
        assert!(e.contains(why) && e.contains("generating `bad`"), "{e}");
        assert!(s.submit("see bad").is_err());
        assert_eq!(s.submit(".s").unwrap(), "[ 77 ]");
    }
    assert!(s.submit("[ 5 ] constant n 1 0 /").is_err());
    assert_eq!(s.submit("[ 9 ] CONSTANT n n").unwrap(), "[ 77, 9 ]");
    assert!(s.submit("[ 1 ] variable x").is_err());
}

#[test]
fn named_captures_use_stack_order_and_preserve_independent_values() {
    let mut s = Session::default();
    assert_eq!(
        s.run(include_str!("fixtures/affine.kf")).unwrap(),
        "[ -32 ]"
    );
    assert_eq!(
        s.submit("4 twice-plus-three 4 reverse-scale").unwrap(),
        "[ -32, 11, -11 ]"
    );
    let text = s.submit("see twice-plus-three").unwrap();
    assert!(
        text.contains("scale=2") && text.contains("offset=3"),
        "{text}"
    );
    s.submit("define: choose captures( a i32 B i32 ) ( i32 -- i32 ) IF param A ELSE param b param B + THEN ;").unwrap();
    assert_eq!(
        s.submit("[ 7 dup 1+ ] make choose pick-two 0 pick-two 1 pick-two")
            .unwrap(),
        "[ -32, 11, -11, 16, 7 ]"
    );
    s.submit("define: one captures( x i32 ) ( -- i32 ) param x ; 2 make one two")
        .unwrap();
    assert!(s.submit("two").unwrap().ends_with(", 2 ]"));
}

#[test]
fn reject_bad_capture_contracts_at_definition_or_application() {
    let mut s = Session::default();
    s.submit("define: add-pair captures( a i32 b i32 ) ( -- i32 ) param a param b + ;")
        .unwrap();
    for (code, why) in [
        ("define: bad captures( ) ( -- ) ;", "empty"),
        (
            "define: bad captures( a i32 A i32 ) ( -- i32 ) param a ;",
            "duplicate",
        ),
        (
            "define: bad captures( text String ) ( -- String ) param text ;",
            "i32",
        ),
        (
            "define: bad captures( a i32 ) ( -- i32 ) param missing ;",
            "unknown capture",
        ),
        ("define: bad captures( a i32 ) ( -- i32 ) 1 ;", "unused"),
        (
            "define: bad captures( a i32 ) ( -- i32 ) param ;",
            "capture name",
        ),
        ("[ 1 ] make add-pair bad", "2 i32"),
        ("1 make add-pair bad", "2 i32"),
        ("[ 3 4 5 ] make add-pair bad", "2 i32"),
        ("[ 3 \"a\" string ] make add-pair bad", "not allowed"),
    ] {
        let e = s.submit(code).unwrap_err();
        assert!(e.contains(why), "{code}: {e}");
        assert!(s.submit("see bad").is_err());
    }
}

#[test]
fn code_has_its_own_stack_and_does_not_renumber_tokens() {
    let code = include_str!("fixtures/quotation.kf");
    let module = check(code).unwrap();
    assert_eq!(module.words().len(), 6);
    let mut s = Session::default();
    s.submit(code).unwrap();
    s.submit("7 5 ' branch").unwrap();
    s.submit("[ { depth + } ] make twice add-depth").unwrap();
    assert_eq!(s.submit("execute 1 add-depth").unwrap(), "[ 7, 20, 7 ]");
    assert!(s.submit("see add-depth").unwrap().contains("step=code"));
    assert_eq!(
        s.submit("[ 40 plus-two ] constant answer answer").unwrap(),
        "[ 7, 20, 7, 42 ]"
    );
    s.submit("define: fixed captures( before i32 action code( i32 -- i32 ) after i32 ) ( -- i32 ) param before splice action param after + ;").unwrap();
    s.submit("[ 1 2 + { 2* } 4 ] make fixed ten").unwrap();
    assert!(s.submit("ten").unwrap().ends_with(", 10 ]"));
}

#[test]
fn splices_move_owners_and_opaque_helpers_preserve_staging_restrictions() {
    let mut s = Session::default();
    s.submit("define: edit captures( action code( String -- String ) ) ( String -- String ) splice action splice action ;").unwrap();
    s.submit("[ { \"!\" append } ] make edit shout").unwrap();
    assert_eq!(s.submit("\"a\" string shout & len nip").unwrap(), "[ 3 ]");
    assert!(
        s.submit("\"a\" string & swap shout")
            .unwrap_err()
            .contains("borrowed")
    );
    s.submit("define: act captures( f code( -- i32 ) ) ( -- i32 ) splice f ;")
        .unwrap();
    s.submit("[ { 65 emit 9 } ] make act loud").unwrap();
    assert!(s.take_output().is_empty());
    assert!(
        s.submit("[ loud ] constant quiet")
            .unwrap_err()
            .contains("not allowed")
    );
    assert_eq!(s.submit("loud").unwrap(), "[ 3, 9 ]");
    assert_eq!(s.take_output(), "A");
    assert!(
        s.submit("[ { 1+ } ] make act bad")
            .unwrap_err()
            .contains("underflow")
    );
}

#[test]
fn malformed_quotations_never_publish_helpers_or_borrow_a_caller_stack() {
    let mut s = Session::default();
    s.submit("define: once captures( f code( i32 -- i32 ) ) ( i32 -- i32 ) splice f ; 7")
        .unwrap();
    for (bad, why) in [
        ("[ { drop } ] make once bad", "stack effect"),
        ("[ { >r } ] make once bad", "unbalanced"),
        ("[ { drop \"a\" string & } ] make once bad", "escape"),
        (
            "[ { later } ] make once bad : later ( i32 -- i32 ) 1+ ;",
            "forward",
        ),
        ("[ { bad } ] make once bad", "recursive"),
        ("[ { { 1+ } } ] make once bad", "nested"),
        ("[ 1 ] make once bad", "quotation"),
        ("[ { 1+ } ] constant bad", "quotation"),
        (
            "define: bad captures( x i32 ) ( -- i32 ) splice x ;",
            "code",
        ),
        (
            "define: bad captures( x code( -- i32 ) ) ( -- i32 ) param x ;",
            "splice",
        ),
        (
            "define: bad captures( f code( String -- ) ) ( String -- ) & swap splice f drop ;",
            "borrowed",
        ),
        ("splice f", "defining word"),
    ] {
        let err = s.submit(bad).unwrap_err();
        assert!(err.contains(why), "{bad}: {err}");
        assert!(s.submit("see bad").is_err());
        assert_eq!(s.submit(".s").unwrap(), "[ 7 ]");
    }
    assert!(s.submit(include_str!("fixtures/bad-splice.kf")).is_err());
    assert_eq!(s.submit("[ { 1+ } ] make once good good").unwrap(), "[ 8 ]");
}

#[test]
fn private_calls_have_no_dictionary_names_and_count_against_generation_limits() {
    let mut s = Session::default();
    s.submit("define: emit-two captures( a code( -- i32 ) b code( -- i32 ) ) ( -- i32 ) splice a splice b - ;").unwrap();
    s.submit("[ { 10 } { 3 } ] make emit-two seven").unwrap();
    assert_eq!(s.submit("seven").unwrap(), "[ 7 ]");
    let src = (0..85)
        .map(|i| format!("[ {{ 1 }} {{ 2 }} ] make emit-two result{i} "))
        .collect::<String>();
    assert!(s.submit(&src).unwrap_err().contains("256"));
    assert!(s.submit("see result0").is_err());
    assert_eq!(s.submit("seven").unwrap(), "[ 7, 7 ]");
    let err = check(include_str!("fixtures/bad-splice.kf")).unwrap_err();
    assert!(err.message.contains("quotation"));
    assert!(err.expansion_span.is_some());
}

#[test]
fn hidden_dependencies_and_runtime_output_follow_the_fragment() {
    use kforth::backend::{Target, emit};
    let src = "define: run captures( task code( -- i32 ) ) ( -- i32 ) splice task ; [ { \"abc\" string & crc32 nip } ] make run digest export : read ( -- i32 ) digest ;";
    let module = check(src).unwrap();
    let p = emit(&module, Target::Wasm).unwrap();
    assert!(p.manifest.contains("crc = "));
    assert!(!p.source.contains("__kf_output_ptr"));
    let mut s = Session::default();
    s.submit(src).unwrap();
    assert_eq!(s.submit("read").unwrap(), "[ 891568578 ]");
}

#[test]
fn compiler_words_expand_in_place_with_fresh_ids_and_no_runtime_call() {
    let src = include_str!("fixtures/recipe.kf");
    let m = check(src).unwrap();
    let code = &m.words()[3].instructions;
    assert_eq!(
        code.iter().map(|i| i.op).collect::<Vec<_>>(),
        [
            Op::Dup,
            Op::Multiply,
            Op::Integer(5),
            Op::Add,
            Op::Quote(0),
            Op::Execute
        ]
    );
    let mut s = Session::default();
    assert_eq!(s.run(src).unwrap(), "[ 42 ]");
    s.submit(": twice-finished ( i32 -- i32 ) finish! finish! ;")
        .unwrap();
    assert_eq!(s.submit("1 twice-finished").unwrap(), "[ 42, 55 ]");
    assert!(s.submit("see finish!").unwrap().contains("Compiler"));
    s.submit(
        "compiler: size! ( i32 -- i32 ) postpone depth postpone + ; : apply ( i32 -- i32 ) size! ;",
    )
    .unwrap();
    assert_eq!(s.submit("2 apply").unwrap(), "[ 42, 55, 5 ]");
    s.submit("compiler: push! ( String -- i32 ) postpone & postpone len postpone nip ; : bytes ( String -- i32 ) push! ;").unwrap();
    assert_eq!(s.submit("\"é\" string bytes").unwrap(), "[ 42, 55, 5, 2 ]");
    assert!(
        s.submit(": bad ( String -- ) & swap push! drop drop ;")
            .unwrap_err()
            .contains("borrowed")
    );
}

#[test]
fn compiler_words_are_closed_bounded_and_transactional() {
    let mut s = Session::default();
    s.submit(include_str!("fixtures/recipe.kf")).unwrap();
    for (bad, why) in [
        ("3 square!", "compiler word"),
        ("' square!", "user word"),
        ("[ 3 square! ] constant bad", "compiler word"),
        ("compiler: bad ( -- i32 ) 3 ;", "literal"),
        ("compiler: bad ( -- i32 ) literal dup ;", "integer"),
        ("compiler: bad ( -- i32 ) postpone bad ;", "recursive"),
        (
            "compiler: bad ( -- i32 ) postpone late ; : late ( -- i32 ) 3 ;",
            "forward",
        ),
        ("compiler: bad ( -- i32 ) postpone if ;", "control"),
        ("compiler: bad ( -- i32 ) postpone unknown ;", "unknown"),
        (
            "compiler: bad ( -- ) postpone r> postpone drop ;",
            "underflow",
        ),
        (": bad ( -- i32 ) square! ;", "underflow"),
        ("compiler: bad ( i32 -- ) postpone dup ;", "stack effect"),
    ] {
        let err = s.submit(bad).unwrap_err();
        assert!(err.contains(why), "{bad}: {err}");
        assert!(s.submit("see bad").is_err());
    }
    for double in [false, true] {
        let mut definitions = String::from("compiler: e0 ( i32 -- i32 ) postpone 1+ ; ");
        for i in 1..34 {
            let call = format!("postpone e{} ", i - 1);
            definitions += &format!(
                "compiler: e{i} ( i32 -- i32 ) {} ; ",
                call.repeat(if double { 2 } else { 1 })
            );
        }
        let err = s.submit(&definitions).unwrap_err();
        assert!(
            err.contains(if double { "16384" } else { "expansion depth" }),
            "{err}"
        );
        assert!(s.submit("see e0").is_err());
    }
    assert_eq!(s.submit("6 recipe").unwrap(), "[ 42 ]");
}

#[test]
fn unused_recipes_do_not_change_wasm_imports_output_or_dependencies() {
    use kforth::backend::{Target, emit};
    let src = "compiler: unused ( String -- ) postpone & postpone crc32 postpone . postpone drop ; export : zero ( -- i32 ) 0 ;";
    let p = emit(&check(src).unwrap(), Target::Wasm).unwrap();
    assert!(!p.source.contains("__kf_output_ptr"));
    assert!(!p.manifest.contains("crc"));
    assert!(!p.source.contains("fn word_0("));
}

#[test]
fn inspect_expansions_and_recover_in_both_interactive_engines() {
    let mut s = Session::default();
    assert_eq!(
        s.run(include_str!("../examples/metaprogramming.kf"))
            .unwrap(),
        "[ 42 ]"
    );
    assert!(s.submit("words").unwrap().contains("double! [compiler]"));
    for (word, hint) in [
        ("compiler:", "postpone"),
        ("captures(", "declaration order"),
        ("code(", "splice"),
        ("lift", "n=20"),
        ("lift", "step=code"),
        ("base", "20"),
    ] {
        let doc = s.submit(&format!("see {word}")).unwrap();
        assert!(doc.contains(hint), "{doc}");
    }
    s.submit("1 ' lift").unwrap();
    assert!(
        s.submit("[ 3 { drop } ] make boost bad")
            .unwrap_err()
            .contains("generating `bad`")
    );
    assert_eq!(s.submit("execute").unwrap(), "[ 42, 42 ]");
}
