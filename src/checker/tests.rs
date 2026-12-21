use super::*;
use crate::check;

fn i32_value(id: usize) -> Value {
    Value { id, ty: Type::I32 }
}

#[test]
fn lowers_the_math_example_in_definition_order() {
    let source = include_str!("../../examples/math.kf");
    let module = check(source).unwrap();
    let [square, calculate, main] = module.words() else {
        panic!("expected three words")
    };
    assert_eq!(square.name, "square");
    assert!(square.exported && calculate.exported && !main.exported);
    assert_eq!(square.inputs, [i32_value(0)]);
    let dup = &square.instructions[0];
    assert_eq!(dup.op, Op::Dup);
    assert_eq!(dup.inputs, square.inputs);
    assert_eq!(dup.outputs, [i32_value(0), i32_value(1)]);
    let mul = &square.instructions[1];
    assert_eq!(mul.op, Op::Multiply);
    assert_eq!(mul.inputs, dup.outputs);
    assert_eq!(mul.outputs, [i32_value(2)]);
    assert_eq!(square.output, Some(i32_value(2)));
    assert_eq!(calculate.instructions[0].op, Op::Add);
    assert_eq!(calculate.instructions[1].op, Op::Call(0));
    assert_eq!(main.instructions[0].op, Op::Integer(3));
    let call = &main.instructions[2];
    assert_eq!(&source[call.span.clone()], "calculate");
    assert_eq!(call.op, Op::Call(1));
    assert_eq!(call.inputs, [i32_value(0), i32_value(1)]);
    assert_eq!(call.outputs, [i32_value(2)]);
    assert_eq!(main.output, Some(i32_value(2)));
}

#[test]
fn shuffles_and_calls_preserve_the_prefix_and_use_fresh_results() {
    let source = ": identity ( i32 -- i32 ) ;
                  : discard ( i32 -- ) drop ;
                  : test ( -- i32 ) 11 22 swap identity discard ;";
    let module = check(source).unwrap();
    let word = &module.words()[2];
    assert_eq!(word.instructions[2].outputs, [i32_value(1), i32_value(0)]);
    assert_eq!(word.instructions[3].inputs, [i32_value(0)]);
    assert_eq!(word.instructions[3].outputs, [i32_value(2)]);
    assert!(word.instructions[4].outputs.is_empty());
    assert_eq!(word.output, Some(i32_value(1)));
}

#[test]
fn allows_library_only_sources_and_empty_effects() {
    check(": noop ( -- ) ; export : run ( -- ) noop ;").unwrap();
    check("export : value ( -- i32 ) -2147483648 ;").unwrap();
}

fn rejects(source: &str, token: &str, reason: &str) {
    let error = check(source).unwrap_err();
    assert_eq!(&source[error.span.clone()], token, "{error:?}");
    assert!(error.message.contains(reason), "{source:?} gave {error:?}");
}

#[test]
fn each_definition_is_checked_in_isolation() {
    for body in ["dup", "1 +", "swap", "drop", "1 *"] {
        rejects(
            &format!(": broken ( -- ) {body} ;"),
            body.split_whitespace().last().unwrap(),
            "underflow",
        );
    }
    rejects(
        ": bad ( -- ) drop ; : caller ( -- ) 1 bad ;",
        "drop",
        "underflow",
    );
    rejects(
        ": plus ( i32 i32 -- i32 ) + ; : w ( -- i32 ) 3 plus ;",
        "plus",
        "underflow",
    );
    rejects(": w ( i32 -- i32 ) dup ;", ";", "expected 1");
    rejects(": w ( -- i32 ) ;", ";", "expected 1");
    rejects(": w ( -- ) 3 ;", ";", "expected 0");
}

#[test]
fn rejects_name_and_host_contract_violations() {
    rejects(": w ( -- ) ; : w ( -- ) ;", "w", "duplicate");
    for name in [
        "dup", "swap", "drop", "string", "export", "String", "i32", "len",
    ] {
        rejects(&format!(": {name} ( -- ) ;"), name, "reserved");
    }
    rejects(": w ( -- ) missing ;", "missing", "unknown");
    rejects(": w ( -- ) w ;", "w", "recursive");
    rejects(": w ( -- ) next ; : next ( -- ) ;", "next", "forward");
    rejects("export : main ( -- i32 ) 0 ;", "main", "private");
    rejects(": main ( i32 -- i32 ) ;", "main", "( -- i32 )");
    rejects("export : bad ( String -- ) drop ;", "String", "export");
    rejects("export : bad ( -- String ) ;", "String", "export");
}

#[test]
fn checks_builtin_operands_calls_and_results_by_type() {
    rejects(": bad ( -- String ) 7 ;", ";", "expected String");
    rejects(": bad ( -- i32 ) \"a\" string ;", ";", "found String");
    rejects(": bad ( -- String ) \"a\" ;", ";", "found str");
    rejects(": bad ( -- i32 ) 1 \"x\" + ;", "+", "expected i32");
    rejects(": bad ( -- ) 1 string drop ;", "string", "expected str");
    rejects(
        ": bad ( -- ) \"x\" clone drop drop ;",
        "clone",
        "expected String",
    );
    rejects(
        ": bad ( String -- String ) 1 append ;",
        "append",
        "expected str",
    );
    rejects(
        ": f ( String i32 -- ) drop drop ; : w ( -- ) 2 \"a\" string f ;",
        "f",
        "expected String",
    );
    check(": f ( String i32 -- ) drop drop ; : w ( -- ) \"a\" string 2 f ;").unwrap();
}

#[test]
fn copy_and_clone_have_distinct_effects() {
    check(": ok ( -- ) \"abc\" dup drop drop ;").unwrap();
    check(": ok ( -- ) \"a\" string clone drop drop ;").unwrap();
    rejects(
        include_str!("../../tests/fixtures/duplicate-owner.kf"),
        "dup",
        "clone",
    );
    rejects(": bad ( -- ) \"a\" string drop drop ;", "drop", "underflow");
    rejects(
        ": consume ( String -- ) drop ; : bad ( String -- ) consume consume ;",
        "consume",
        "underflow",
    );
    let module = check(include_str!("../../tests/fixtures/owned.kf")).unwrap();
    let clone = &module.words()[1].instructions[0];
    assert_eq!(clone.outputs[0], clone.inputs[0]);
    assert_ne!(clone.outputs[1].id, clone.inputs[0].id);
    let call = &module.words()[2].instructions[2];
    assert_ne!(call.inputs[0].id, call.outputs[0].id);
    assert_eq!(call.outputs[0].ty, Type::String);
}

#[test]
fn loan_conflicts_identify_the_operation_and_live_borrow() {
    for (body, bad, loan) in [
        ("& swap drop", "drop", "&"),
        ("& swap &mut", "&mut", "&"),
        ("&mut swap &", "&", "&mut"),
        ("&mut swap &mut", "&mut", "&mut"),
        ("& swap & drop drop", "drop", "&"),
        ("& swap & len drop drop", "drop", "&"),
        ("& swap consume", "consume", "&"),
        ("&mut swap \"x\" append", "append", "&mut"),
        ("& swap clone", "clone", "&"),
        ("&mut swap drop", "drop", "&mut"),
        ("&", ";", "&"),
    ] {
        let source = format!(": consume ( String -- ) drop ; : w ( -- ) \"a\" string {body} ;");
        let error = check(&source).unwrap_err();
        assert_eq!(&source[error.span.clone()], bad, "{body} gave {error:?}");
        assert_eq!(error.span.start, source.rfind(bad).unwrap());
        assert!(error.message.contains("borrow"), "{error:?}");
        let start = source.find('&').unwrap();
        assert_eq!(error.borrow_span, Some(start..start + loan.len()), "{body}");
    }
}

#[test]
fn references_are_local_and_linear() {
    rejects(": w ( String -- ) & dup ;", "dup", "reference");
    rejects(": w ( String -- ) &mut dup ;", "dup", "reference");
    rejects(
        ": w ( String -- ) & \"x\" push ;",
        "push",
        "expected &mut String",
    );
    rejects(": w ( String -- ) &mut len ;", "len", "expected &String");
    rejects(": w ( -- ) 1 & ;", "&", "expected String");
    rejects(": w ( -- ) \"x\" &mut ;", "&mut", "expected String");
    rejects(
        ": f ( String -- ) drop ; : w ( String -- ) & f ;",
        "f",
        "found &String",
    );
    rejects(": escape ( String -- &String ) & ;", "&String", "type");
    rejects(": w ( String -- String ) & ;", ";", "borrow");
}

#[test]
fn loans_end_by_identity_and_allow_independent_owners() {
    check(": w ( -- ) \"a\" string & swap & drop swap drop &mut drop drop ;").unwrap();
    check(": w ( String -- ) & \"b\" string &mut \"x\" push drop drop drop ;").unwrap();
    check(": w ( String -- String ) &mut \"x\" push & len drop &mut \"y\" push ;").unwrap();
    check(include_str!("../../examples/text.kf")).unwrap();
    check(include_str!("../../tests/fixtures/borrowed.kf")).unwrap();
}

#[test]
fn prompt_checks_definitions_then_allows_multiple_results() {
    let prompt = submission(": sq ( i32 -- i32 )\n dup * ; sq \"x\"", &[Type::I32]).unwrap();
    assert_eq!(prompt.module.words().len(), 1);
    assert_eq!(prompt.instructions[0].op, Op::Call(0));
    assert_eq!(
        prompt.outputs.iter().map(|v| v.ty).collect::<Vec<_>>(),
        [Type::I32, Type::Str]
    );
    assert!(submission(": bad ( -- ) 1 ;", &[]).is_err());
    assert!(check("1 2 +").is_err());
}

#[test]
fn prompt_rejects_loan_escape_and_reports_input_spans() {
    let err = submission("& swap drop", &[Type::String]).unwrap_err();
    assert_eq!(err.span, 7..11);
    assert_eq!(err.borrow_span, Some(0..1));
    assert!(submission("&", &[Type::String]).is_err());
    assert!(submission("& len", &[Type::String]).is_ok());
}

#[test]
fn image_loans_reject_conflicts_and_mixed_resource_types() {
    for (expr, bad, loan) in [
        ("& swap drop", "drop", "&"),
        ("& swap & drop drop", "drop", "&"),
        ("& swap & width drop drop", "drop", "&"),
        ("& swap &mut", "&mut", "&"),
        ("&mut swap &", "&", "&mut"),
        ("& swap clone", "clone", "&"),
        ("& swap grayscale", "grayscale", "&"),
        ("&mut swap take", "take", "&mut"),
    ] {
        let src = format!(": take ( Image -- ) drop ; sample {expr}");
        let e = submission(&src, &[]).unwrap_err();
        assert_eq!(e.span.start, src.rfind(bad).unwrap(), "{src} {e:?}");
        assert_eq!(e.borrow_span.unwrap().start, src.find(loan).unwrap());
        assert!(e.message.contains("Image"));
    }
    for (src, reason) in [
        ("sample dup", "clone"),
        ("sample &", "escape"),
        ("sample & len", "expected &String"),
        ("sample &mut width", "expected &Image"),
        ("sample & invert", "expected &mut Image"),
        ("\"s\" string &mut invert", "found &mut String"),
        ("sample &mut \"!\" push", "expected &mut String"),
        ("sample & 0 sample red", "expected i32"),
        ("sample & 0 0 red drop &mut", "escape"),
        ("export : bad ( Image -- ) drop ;", "export"),
        ("export : bad ( -- Image ) sample ;", "export"),
        (": bad ( -- &Image ) ;", "type"),
        ("unregistered", "unknown"),
    ] {
        let err = submission(src, &[]).unwrap_err();
        assert!(err.message.contains(reason), "{src}: {err:?}");
    }
}

#[test]
fn image_reads_release_one_loan_and_allow_reuse() {
    for word in crate::bindings::IMAGES
        .iter()
        .map(|w| w.name)
        .chain(["Image"])
    {
        rejects(&format!(": {word} ( -- ) ;"), word, "reserved");
    }
    let s = submission(": edit ( Image -- Image ) grayscale &mut invert ; sample & swap & height drop swap width drop edit & 0 0 red",&[]).unwrap();
    assert_eq!(s.outputs[0].ty, Type::Image);
    assert_eq!(s.outputs[1].ty, Type::I32);
    assert!(check(": mixed ( Image String -- Image ) &mut \"b\" push drop &mut invert ;").is_ok());
}

#[test]
fn lookup_folds_case_and_preserves_diagnostic_spelling() {
    check(
        ": To-Size ( STRING -- I32 ) & LEN SWAP DROP ; : Main ( -- I32 ) \"Hi\" STRING to-SIZE ;",
    )
    .unwrap();
    for name in ["DuP", "RED", "eXport", "iMaGe", "sTr", "&MuT"] {
        rejects(&format!(": {name} ( -- ) ;"), name, "reserved");
    }
    rejects(": X? ( -- ) ; : x? ( -- ) ;", "x?", "duplicate");
    rejects(": Recur ( -- ) rECUR ;", "rECUR", "recursive");
    rejects(": a ( -- ) B ; : b ( -- ) ;", "B", "forward");
    rejects(": MAIN ( -- ) ;", "MAIN", "private");
}

#[test]
fn stack_copies_get_new_ids_while_shuffles_only_reorder() {
    for (word, expected) in [
        ("over", vec![0, 1, 2, 3, 4]),
        ("tuck", vec![0, 1, 3, 2, 4]),
        ("2dup", vec![0, 1, 2, 3, 4, 5]),
        ("2swap", vec![2, 3, 0, 1]),
        ("2over", vec![0, 1, 2, 3, 4, 5]),
        ("nip", vec![0, 1, 3]),
        ("rot", vec![0, 2, 3, 1]),
        ("-rot", vec![0, 3, 1, 2]),
    ] {
        let result = submission(word, &[Type::I32; 4]).unwrap();
        assert_eq!(
            result.outputs.iter().map(|v| v.id).collect::<Vec<_>>(),
            expected,
            "{word}"
        );
    }
}

#[test]
fn dictionary_stack_rules_account_for_every_original_once() {
    for &(name, effect, _, op) in BUILTINS {
        let Op::Stack(rule) = op else { continue };
        let mut used: Vec<_> = rule.keep.iter().chain(rule.discard).copied().collect();
        used.sort_unstable();
        assert_eq!(used, (0..rule.arity()).collect::<Vec<_>>(), "{name}");
        assert!(rule.copy.iter().all(|i| rule.keep.contains(i)));
        let (inputs, outputs) = effect.split_once("--").unwrap();
        let labels: Vec<_> = inputs.split_whitespace().collect();
        assert_eq!(labels.len(), rule.arity(), "{name}");
        let actual: Vec<_> = rule
            .keep
            .iter()
            .chain(rule.copy)
            .map(|&i| labels[i])
            .collect();
        assert_eq!(
            actual,
            outputs.split_whitespace().collect::<Vec<_>>(),
            "{name}"
        );
    }
}

#[test]
fn division_produces_distinct_ids_below_the_next_operation() {
    let s = submission("99 -17 5 /mod -", &[]).unwrap();
    let division = &s.instructions[3];
    assert_eq!(division.prefix_len, 1);
    assert_eq!(division.inputs, [i32_value(1), i32_value(2)]);
    assert_eq!(division.outputs, [i32_value(3), i32_value(4)]);
    assert_eq!(s.instructions[4].inputs, division.outputs);
    assert_eq!(s.outputs, [i32_value(0), i32_value(5)]);
    assert!(check(": bad ( -- i32 ) 7 3 /mod ;").is_err());
    assert!(check(": lazy ( -- i32 ) 10 0 / ;").is_ok());
    for (source, reason) in [
        ("1 -", "need 2"),
        ("1 2 */mod", "need 3"),
        ("sample 1 mod", "expected i32, found Image"),
        ("sample & abs", "expected i32, found &Image"),
        (r#"1 "x" 3 */"#, "expected i32, found str"),
        (": MAX ( -- ) ;", "reserved word"),
    ] {
        let error = submission(source, &[]).unwrap_err();
        assert!(error.message.contains(reason), "{source}: {error:?}");
    }
}

#[test]
fn branches_keep_common_values_and_assign_distinct_ids_to_the_rest() {
    let p = submission("9 1 IF 2 ELSE 3 THEN +", &[]).unwrap();
    let code = &p.instructions;
    assert_eq!(code.len(), 8);
    assert_eq!(code[2].inputs, [i32_value(1)]);
    assert_eq!(code[4].inputs, [i32_value(2)]);
    assert_eq!(code[6].inputs, [i32_value(3)]);
    assert_eq!(code[4].outputs, [i32_value(4)]);
    assert_eq!(code[6].outputs, code[4].outputs);
    assert_eq!(code[7].inputs, [i32_value(0), i32_value(4)]);

    let p = submission("sample sample 1 IF swap THEN", &[]).unwrap();
    assert_eq!(p.outputs.iter().map(|v| v.id).collect::<Vec<_>>(), [3, 4]);
    assert!(p.outputs.iter().all(|v| v.ty == Type::Image));
    let module = check(": d ( -- i32 ) depth ; : f ( i32 -- i32 ) IF 9 ELSE d THEN ;").unwrap();
    assert!(module.words()[1].needs_depth);
}

#[test]
fn branches_check_the_skipped_path_and_the_implicit_false_exit() {
    for (src, token, why) in [
        ("IF THEN", "IF", "underflow"),
        ("sample IF THEN", "IF", "expected i32"),
        ("0 IF 1 THEN", "THEN", "height"),
        ("1 IF 5 ELSE sample THEN", "THEN", "type"),
        ("sample 0 IF dup drop THEN", "dup", "owned Image"),
        ("1 IF 2 ELSE missing THEN", "missing", "unknown word"),
        ("3 IF 5 ELSE 1 + THEN", "+", "underflow"),
    ] {
        let e = submission(src, &[]).unwrap_err();
        assert_eq!(&src[e.span.clone()], token, "{src}: {e:?}");
        assert!(e.message.contains(why), "{src}: {e:?}");
    }
}

#[test]
fn branches_track_the_identity_and_position_of_each_live_loan() {
    for src in [
        "sample & 1 IF 2 drop THEN width",
        "sample 1 IF & width drop THEN",
        "sample & 0 IF width ELSE height THEN",
        "sample &mut 1 IF invert ELSE drop THEN",
    ] {
        submission(src, &[]).unwrap_or_else(|e| panic!("{src}: {e:?}"));
    }
    for src in [
        "sample 1 IF & THEN drop",
        "sample & 1 IF drop THEN",
        "sample 0 IF & ELSE & THEN width",
        "sample sample 0 IF & ELSE swap & THEN width",
        "sample sample & 1 IF -rot swap rot THEN width",
        "sample & swap & 1 IF rot swap THEN",
    ] {
        let e = submission(src, &[]).unwrap_err();
        assert_eq!(&src[e.span.clone()], "THEN", "{src}: {e:?}");
        assert!(e.message.contains("loan"), "{src}: {e:?}");
        assert_eq!(&src[e.borrow_span.unwrap()], "&");
    }
}

#[test]
fn return_stack_slots_keep_loan_identity_and_peeks_are_copies() {
    let p = submission("9 >r R@ r> +", &[]).unwrap();
    assert_eq!(p.instructions[2].outputs, [i32_value(1)]);
    assert_eq!(p.instructions[3].outputs, [i32_value(0)]);
    assert_eq!(p.instructions[4].inputs, [i32_value(1), i32_value(0)]);
    for src in [
        "sample & >r r> width",
        "sample & swap >r width r>",
        "sample &mut >r 7 drop r> invert",
        "sample & >r 0 IF 9 drop THEN r> width",
        "sample & swap >r 0 IF width ELSE height THEN r>",
    ] {
        submission(src, &[]).unwrap_or_else(|e| panic!("{src}: {e:?}"));
    }
    for src in [
        "sample & >r drop r> drop",
        "sample & >r &mut",
        "sample &mut >r &",
    ] {
        let e = submission(src, &[]).unwrap_err();
        assert!(e.borrow_span.is_some(), "{src}: {e:?}");
    }
}

#[test]
fn return_stack_is_bounded_balanced_and_private_to_the_current_word() {
    for (src, why) in [
        ("R>", "return stack underflow"),
        ("r@", "return stack underflow"),
        ("9 >R", "unbalanced return stack"),
        (": bad ( i32 -- ) >r ;", "unbalanced return stack"),
        (
            ": steal ( -- i32 ) r> ; 8 >r steal",
            "return stack underflow",
        ),
        ("sample >r r@ r>", "owned Image"),
        ("sample & >r r@ r>", "reference"),
        ("1 IF 5 >R THEN", "return stack height"),
        ("1 IF 5 >R ELSE sample >R THEN R>", "return stack type"),
        (
            "sample sample & >r >r >r 1 IF r> r> swap >r >r THEN",
            "live loan",
        ),
    ] {
        let err = submission(src, &[]).unwrap_err();
        assert!(err.message.contains(why), "{src}: {err:?}");
    }
    let full = "1 >r ".repeat(1024);
    assert!(submission(&format!("{full}{}", "r> drop ".repeat(1024)), &[]).is_ok());
    assert!(
        submission(&format!("{full}2 >r"), &[])
            .unwrap_err()
            .message
            .contains("1024")
    );
}

#[test]
fn loop_header_and_exit_are_distinct_on_both_stacks() {
    let countdown = submission("77 3 BEGIN dup 0> WHILE 1- REPEAT", &[]).unwrap();
    assert_eq!(countdown.outputs.len(), 2);
    assert_eq!(countdown.outputs[0], i32_value(0));
    assert_ne!(countdown.outputs[1], i32_value(1));
    assert_eq!(
        submission("1 BEGIN 1- dup 0= UNTIL", &[])
            .unwrap()
            .outputs
            .len(),
        1
    );
    let exit = submission("BEGIN 9 >r 5 0 WHILE drop r> drop REPEAT r>", &[]).unwrap();
    assert_eq!(exit.outputs.len(), 2);
    for src in [
        "sample & >r 3 BEGIN 1- dup 0= UNTIL drop r> width",
        "sample 3 BEGIN dup 0> WHILE swap grayscale swap 1- REPEAT",
        "3 0 >r BEGIN dup 0> WHILE dup r> + >r 1- REPEAT drop r>",
        "sample & swap >r BEGIN 1 UNTIL r> swap width",
    ] {
        submission(src, &[]).unwrap_or_else(|e| panic!("{src}: {e:?}"));
    }
}

#[test]
fn loop_rejection_reports_the_test_or_repeat_and_outstanding_loan() {
    for (src, marker, reason) in [
        ("begin until", "until", "underflow"),
        ("BEGIN sample WHILE REPEAT", "WHILE", "expected i32"),
        ("BEGIN 0 WHILE 42 REPEAT", "REPEAT", "data stack height"),
        ("sample BEGIN drop 1 UNTIL", "UNTIL", "data stack height"),
        ("sample BEGIN drop 42 1 UNTIL", "UNTIL", "data stack type"),
        (
            "1 >r BEGIN 0 WHILE r> drop REPEAT r>",
            "REPEAT",
            "return stack height",
        ),
        (
            "1 >r BEGIN r> drop sample >r 1 UNTIL r>",
            "UNTIL",
            "return stack type",
        ),
        ("sample BEGIN & 1 UNTIL", "UNTIL", "loan"),
        ("sample BEGIN & 0 WHILE drop REPEAT drop", "WHILE", "loan"),
        (
            "sample & >r BEGIN r> drop & >r 0 UNTIL r> drop",
            "UNTIL",
            "loan",
        ),
        (
            "sample sample & >r BEGIN swap 1 UNTIL r> drop",
            "UNTIL",
            "loan",
        ),
    ] {
        let e = submission(src, &[]).unwrap_err();
        assert_eq!(&src[e.span.clone()], marker, "{src}: {e:?}");
        assert!(e.message.contains(reason), "{src}: {e:?}");
        if reason == "loan" {
            assert_eq!(&src[e.borrow_span.unwrap()], "&");
        }
    }
}

#[test]
fn output_effects_consume_exactly_one_integer_or_nothing() {
    let p = submission("99 65 emit cr 7 .", &[]).unwrap();
    assert_eq!(p.outputs, [i32_value(0)]);
    for (src, msg) in [
        (".", "underflow"),
        ("emit", "underflow"),
        ("sample .", "expected i32"),
        ("\"A\" emit", "expected i32"),
    ] {
        assert!(submission(src, &[]).unwrap_err().message.contains(msg));
    }
}

#[test]
fn library_calls_preserve_user_word_order_and_check_ordinary_effects() {
    let module = check(": a ( -- ) space ; : b ( -- ) a 2 spaces ;").unwrap();
    assert_eq!(module.words().len(), 2);
    assert_eq!(module.words()[0].name, "a");
    assert_eq!(module.words()[1].instructions[0].op, Op::Call(0));
    assert!(
        check(": bad ( -- ) spaces ;")
            .unwrap_err()
            .message
            .contains("underflow")
    );
    assert!(
        check(": bad ( -- ) sample spaces ;")
            .unwrap_err()
            .message
            .contains("expected i32")
    );
    assert!(
        check(": a ( -- ) space b ; : b ( -- ) ;")
            .unwrap_err()
            .message
            .contains("forward call")
    );
}

#[test]
fn bundled_definitions_use_their_own_diagnostics() {
    let err = check_library(": space ( -- ) 32 emit ;\n: spaces ( i32 -- ) twice ;").unwrap_err();
    assert!(
        err.contains("standard.kf:2:21") && err.contains("unknown word"),
        "{err}"
    );
}

#[test]
fn assertion_frames_are_private_typed_and_balanced() {
    let ok = check(
        ": square ( i32 -- i32 ) dup * ; test: pair T{ 7 square 2 -> 49 2 }T T{ 1 0 / -> trap }T ;",
    )
    .unwrap();
    assert_eq!(ok.words().len(), 1);
    for (s, why) in [
        ("1 -> 1 2", "arity"),
        ("1 -> 1 +", "underflow"),
        ("drop -> trap", "underflow"),
        ("1 >r ->", "return stack"),
        ("\"hi\" string -> 0", "i32"),
        ("-> \"s\"", "i32"),
        ("\"s\" string & -> trap", "borrow"),
        ("pair ->", "unknown"),
    ] {
        let msg = check(&format!("test: pair T{{ {s} }}T ;"))
            .unwrap_err()
            .message;
        assert!(msg.contains(why), "{s}: {msg}");
    }
    assert!(check("test: same T{ -> }T ; test: SAME T{ -> }T ;").is_err());
}

#[test]
fn contract_slots_are_private_affine_and_total() {
    check(": move-it ( s String -- r String ) requires{ s len } ensures{ r len } ;").unwrap();
    check(": f ( x i32 -- y i32 ) ensures{ Y x = } ;").unwrap();
    check("record: Pair ( a i32 b i32 ) ; law: p ( n Pair -- i32 ) n Pair.a n Pair.a = ;").unwrap();
    for (src, reason) in [
        (": f ( x i32 -- i32 ) ;", "unused"),
        (": f ( x i32 X i32 -- ) drop drop ;", "duplicate"),
        (": f ( dup i32 -- i32 ) ;", "shadow"),
        (": f ( -- r i32 ) requires{ r } 1 ;", "result"),
        (": f ( s String -- ) ensures{ s len } drop ;", "entry"),
        (": f ( x i32 -- i32 ) requires{ x } x ;", "unknown"),
        (": f ( -- ) requires{ 1 2 } ;", "flag"),
        ("law: p ( x String -- i32 ) x len ;", "record"),
        ("law: p ( i32 -- i32 ) 1 ;", "named"),
        ("law: p ( x i32 -- i32 ) x x ;", "flag"),
        ("law: p ( x i32 -- i32 ) assume{ x x } x ;", "flag"),
    ] {
        let e = check(src).unwrap_err();
        assert!(e.message.contains(reason), "{src}: {e:?}");
    }
}

#[test]
fn contract_purity_follows_helpers_and_token_flow() {
    check(": ok ( i32 -- i32 ) 0> ; : f ( x i32 -- i32 ) requires{ x ' ok execute } ;").unwrap();
    for src in [
        ": loud ( -- i32 ) 65 emit 1 ; : f ( -- ) requires{ loud } ;",
        ": f ( -- ) requires{ 42 ui-label text! 1 } ;",
        ": f ( -- ) requires{ sample & width nip } ;",
        ": run ( i32 -- i32 ) ; : f ( -- ) requires{ 1 ' run spawn channel 2 ' run spawn send >r recv swap r> join close recv swap close - } ;",
        "0 variable a : read ( -- i32 ) a @ ; : f ( -- ) ensures{ 1 if 1 else read then } ;",
        "0 variable a law: p ( x i32 -- i32 ) assume{ x a ! 1 } x ;",
        ": loud ( -- i32 ) cr 1 ; : ok ( -- i32 ) 1 ; : f ( -- ) requires{ 1 if ' ok else ' loud then execute } ;",
        ": run ( i32 -- i32 ) ; : f ( -- ) requires{ 1 ' run spawn join } ;",
    ] {
        let e = check(src).unwrap_err();
        assert!(e.message.contains("impure"), "{src}: {e:?}");
    }
}

#[test]
fn goal_scope_follows_calls_and_freezes_the_declaration() {
    use crate::checker::goals::*;
    for (prefix, using, body, suffix, ok) in [
        ("", ">r max r> min", ">r max r> min", "", true),
        ("", ">r max r> min", "drop drop", "", false),
        ("", "g", "g", "", false),
        ("goal: h ( i32 i32 i32 -- i32 ) ;", "h", "h", "", false),
        (
            "",
            "f",
            "f",
            ": f ( i32 i32 i32 -- i32 ) drop drop ;",
            false,
        ),
        (
            ": write ( i32 -- ) . ; : h ( i32 i32 i32 -- i32 ) ' write execute drop ;",
            "h",
            "h",
            "",
            false,
        ),
        (
            "module: M : h ( i32 i32 i32 -- i32 ) drop drop ; ;module use: M",
            "M::h",
            "M::h",
            "",
            false,
        ),
        (
            "module: M pub : h ( i32 i32 i32 -- i32 ) drop drop ; ;module use: M",
            "M::h",
            "M::h",
            "",
            true,
        ),
        ("", "drop", "begin 1 until drop drop", "", false),
        (
            "",
            "dup drop",
            &format!("{}drop drop", "dup drop ".repeat(12)),
            "",
            false,
        ),
        ("", "drop", "drop drop ; : z ( -- )", "", false),
        ("", "drop", "drop", "", false),
    ] {
        let s = format!(
            "{prefix} goal: g ( i32 i32 i32 -- i32 ) using: {using} T{{ 1 2 3 g -> 1 }}T ; {suffix}"
        );
        let result = inspect(&s).and_then(|p| p.candidate(0, body).map(|_| ()));
        assert_eq!(result.is_ok(), ok, "{s} {body}: {result:?}");
    }
    let s = "goal: f ( i32 -- i32 ) ; : h ( i32 -- i32 ) f ; law: prop ( x i32 -- i32 ) x h x = ;";
    assert_eq!(inspect(s).unwrap().plans[0].laws, vec![0]);
    assert!(
        inspect(
            "goal: f ( i32 -- i32 ) ; goal: g ( i32 -- i32 ) ; law: p ( x i32 -- i32 ) x f g x = ;"
        )
        .is_err()
    );
}
