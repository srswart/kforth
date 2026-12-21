use super::*;
use crate::checker::submission;

fn execute(program: &Submission<'_>, stack: &[Value]) -> Result<Vec<Value>, &'static str> {
    evaluate(
        program,
        stack,
        &mut Store::default(),
        &mut View::default(),
        None,
        &mut None,
    )
    .map(|(stack, _)| stack)
}

fn run(source: &str) -> Result<Vec<Value>, &'static str> {
    execute(&submission(source, &[]).unwrap(), &[])
}

#[test]
fn interpreter_matches_wrapping_calls_and_preserves_the_prefix() {
    assert_eq!(
        run(": sq ( i32 -- i32 ) dup * ; 2147483647 1 + 7 sq").unwrap(),
        [Value::Int(i32::MIN), Value::Int(49)]
    );
}

#[test]
fn shuffling_owners_and_releasing_references_preserves_identity() {
    let result = run(r#": change ( String -- String ) &mut "!" push ;
        "é" string clone change & swap & len drop swap len"#)
    .unwrap();
    assert_eq!(
        result,
        [
            Value::Owned(Rc::new("é".into())),
            Value::Owned(Rc::new("é!".into())),
            Value::Int(3)
        ]
    );
    let next = submission(
        "drop &mut swap swap \"?\" push",
        &[Type::String, Type::String, Type::I32],
    )
    .unwrap();
    assert_eq!(
        execute(&next, &result).unwrap()[1],
        Value::Owned(Rc::new("é!?".into()))
    );
    assert_eq!(result[1], Value::Owned(Rc::new("é!".into())));
}

#[test]
fn exponential_expansion_is_bounded() {
    let mut s = String::from(": w0 ( -- ) ; ");
    for i in 1..24 {
        s.push_str(&format!(": w{i} ( -- ) w{0} w{0} ; ", i - 1));
    }
    assert!(run(&(s + "w23")).unwrap_err().contains("budget"));
}

#[test]
fn snapshots_keep_reads_cheap_and_writes_independent() {
    let original = run("sample").unwrap();
    let saved = match &original[0] {
        Value::Image(img) => img,
        _ => unreachable!(),
    };
    let execute_next = |s: &str| execute(&submission(s, &[Type::Image]).unwrap(), &original);
    let read = execute_next("& 0 0 red").unwrap();
    assert_eq!(read[1], Value::Int(255));
    assert!(matches!(&read[0],Value::Image(img) if Rc::ptr_eq(saved,img)));
    let copy = execute_next("clone").unwrap();
    assert!(matches!(&copy[1],Value::Image(img) if !Rc::ptr_eq(saved,img)));
    for expr in ["&mut invert", "grayscale"] {
        let result = execute_next(expr).unwrap();
        assert!(matches!(&result[0],Value::Image(img) if !Rc::ptr_eq(saved,img)));
        assert!(
            execute_next(&format!("{expr} & -1 0 red"))
                .unwrap_err()
                .contains("bounds")
        );
        assert_eq!(saved.red(0, 0), Ok(255));
    }
}

#[test]
fn charge_each_pass_and_only_one_snapshot_copy() {
    let original = run("sample").unwrap();
    let code = submission(
        "&mut invert grayscale & width drop & height",
        &[Type::Image],
    )
    .unwrap();
    let bytes = 256 * 256 * 4;
    let mut machine = Machine {
        view: &mut View::default(),
        scope: None,
        jobs: Vec::new(),
        channels: Vec::new(),
        words: &[],
        failure: None,
        stage_site: None,
        storage: &mut Store::default(),
        output: Default::default(),
        steps: 100,
        image_work: 3 * bytes,
        bytes: 0,
    };
    let mut slots = vec![Some(original[0].clone())];
    machine
        .run(&code.instructions, &mut slots, 0, 0, None)
        .unwrap();
    assert_eq!(machine.image_work, 0);
    assert_eq!(slots[code.outputs[1].id], Some(Value::Int(256)));
    let sample = submission("sample clone drop", &[]).unwrap();
    machine.image_work = 2 * bytes - 1;
    assert_eq!(
        machine.run(&sample.instructions, &mut vec![], 0, 0, None),
        Err("image work budget exceeded")
    );
}

#[test]
fn image_calls_release_owners_and_temporary_snapshots() {
    let code = submission(
        ": negative ( Image -- Image ) &mut invert ; clone negative drop drop",
        &[Type::Image],
    )
    .unwrap();
    for _ in 0..4 {
        let input = run("sample").unwrap();
        let Value::Image(img) = &input[0] else {
            unreachable!()
        };
        let weak = Rc::downgrade(img);
        assert!(execute(&code, &input).unwrap().is_empty());
        assert_eq!(Rc::strong_count(img), 1);
        assert_eq!(img.pixels(), Image::sample().pixels());
        drop(input);
        assert!(weak.upgrade().is_none());
    }
}

#[test]
fn conditional_slots_allow_skipped_ids_and_move_selected_values() {
    use Value::Int;
    for (flag, answer) in [(0, 22), (-1, 11), (1, 11), (2, 11)] {
        assert_eq!(
            run(&format!("77 {flag} IF 11 ELSE 22 THEN 1+")).unwrap(),
            [Int(77), Int(answer + 1)]
        );
    }
    for (flag, pair) in [(0, [Int(3), Int(2)]), (1, [Int(2), Int(3)])] {
        let result = run(&format!("{flag} IF 17 5 /mod ELSE 3 dup 1- THEN 2dup")).unwrap();
        assert_eq!(result, [pair.clone(), pair].concat());
    }
    assert_eq!(
        run("7 1 IF ELSE 1 0 / drop THEN 2 3 2dup +").unwrap(),
        [Int(7), Int(2), Int(3), Int(5)]
    );
    let nested = ": d ( -- i32 ) depth ;
                  : f ( i32 -- i32 ) IF 0 IF 99 ELSE d THEN ELSE depth THEN ;
                  5 6 1 f 0 f";
    assert_eq!(run(nested).unwrap(), [Int(5), Int(6), Int(2), Int(3)]);
    // The first result after a skipped arm can be a multi-output operation.
    assert_eq!(run("17 5 0 IF 8 drop THEN /mod").unwrap(), [Int(2), Int(3)]);
    assert_eq!(
        run("4 5 0 IF 8 drop THEN 2dup").unwrap(),
        [Int(4), Int(5), Int(4), Int(5)]
    );
    assert_eq!(run("0 IF 1 0 / ELSE 7 THEN").unwrap(), [Int(7)]);
    assert_eq!(
        run("1 IF 1 0 / ELSE 7 THEN").unwrap_err(),
        "division by zero"
    );
}

#[test]
fn conditional_paths_share_one_budget_and_skip_untaken_work() {
    let code = submission("0 IF sample drop 9 ELSE 1 IF 42 ELSE 7 THEN THEN", &[]).unwrap();
    let mut m = Machine {
        view: &mut View::default(),
        scope: None,
        jobs: Vec::new(),
        channels: Vec::new(),
        words: &[],
        failure: None,
        stage_site: None,
        storage: &mut Store::default(),
        output: Default::default(),
        steps: 6,
        image_work: 0,
        bytes: 0,
    };
    assert_eq!(
        m.run(&code.instructions, &mut vec![], 0, 0, None),
        Err("instruction budget exceeded")
    );
    m.steps = 7;
    let mut slots = vec![];
    m.run(&code.instructions, &mut slots, 0, 0, None).unwrap();
    assert_eq!(m.steps, 0);
    assert_eq!(slots[code.outputs[0].id], Some(Value::Int(42)));
}

#[test]
fn conditional_owner_selection_preserves_allocations_and_reference_slots() {
    let previous = run("sample sample").unwrap();
    for (flag, order) in [(0, [0, 1]), (1, [1, 0])] {
        let s = format!("{flag} IF swap THEN & 0 IF THEN width");
        let code = submission(&s, &[Type::Image; 2]).unwrap();
        let current = execute(&code, &previous).unwrap();
        for (actual, index) in current.iter().zip(order) {
            let (Value::Image(a), Value::Image(b)) = (actual, &previous[index]) else {
                panic!()
            };
            assert!(Rc::ptr_eq(a, b));
        }
        assert_eq!(current[2], Value::Int(256));
    }
}

#[test]
fn return_stack_transfers_reuse_owners_and_select_conditional_results() {
    let image = run("sample").unwrap();
    let checked = submission(">R R> & width", &[Type::Image]).unwrap();
    let out = execute(&checked, &image).unwrap();
    let (Value::Image(a), Value::Image(b)) = (&image[0], &out[0]) else {
        panic!()
    };
    assert!(Rc::ptr_eq(a, b));
    assert_eq!(out[1], Value::Int(256));
    for (flag, expected) in [(0, 7), (1, 5)] {
        assert_eq!(
            run(&format!("42 {flag} IF 5 >r ELSE 7 >r THEN depth r>")).unwrap(),
            [Value::Int(42), Value::Int(1), Value::Int(expected)]
        );
    }
}

#[test]
fn loop_iterations_reuse_slots_and_share_the_instruction_budget() {
    fn count(n: i32, steps: usize) -> Result<(usize, usize), &'static str> {
        let src = format!("{n} BEGIN dup 0> WHILE 1- REPEAT");
        let code = submission(&src, &[]).unwrap();
        let mut m = Machine {
            view: &mut View::default(),
            scope: None,
            jobs: Vec::new(),
            channels: Vec::new(),
            words: &[],
            failure: None,
            stage_site: None,
            storage: &mut Store::default(),
            output: Default::default(),
            steps,
            image_work: 0,
            bytes: 0,
        };
        let mut slots = vec![];
        m.run(&code.instructions, &mut slots, 0, 0, None)?;
        assert_eq!(slots[code.outputs[0].id], Some(Value::Int(0)));
        Ok((slots.len(), slots.capacity()))
    }
    assert_eq!(count(1, 10).unwrap(), count(10000, 100000).unwrap());
    assert_eq!(count(1, 9), Err("instruction budget exceeded"));
    assert_eq!(count(0, 5).unwrap().0, count(1, 10).unwrap().0);
}

#[test]
fn loop_exit_values_include_test_results_and_stable_loans() {
    use Value::Int;
    for (expr, expected) in [
        ("BEGIN 9 >r 5 0 WHILE drop r> drop REPEAT r> +", 14),
        (
            "sample & >r 10 BEGIN 1- dup 0= UNTIL drop r> width nip",
            256,
        ),
        (
            "sample & swap >r 3 BEGIN 1- dup 0= UNTIL drop r> swap width nip",
            256,
        ),
        ("3 BEGIN 1- dup 0= UNTIL 1+", 1),
        ("3 1 IF BEGIN dup 0> WHILE 1- REPEAT THEN", 0),
        ("3 0 IF BEGIN dup 0> WHILE 1- REPEAT THEN", 3),
        ("7 BEGIN 1+ 2 UNTIL", 8),
    ] {
        assert_eq!(run(expr).unwrap(), [Int(expected)], "{expr}");
    }
    assert_eq!(
        run("BEGIN 0 WHILE REPEAT 12 3 /mod").unwrap(),
        [Int(0), Int(4)]
    );
}

#[test]
fn loop_image_writes_detach_the_committed_snapshot_only_once() {
    let input = run("sample").unwrap();
    let program = submission(
        "3 BEGIN dup WHILE swap &mut invert swap 1- REPEAT drop",
        &[Type::Image],
    )
    .unwrap();
    let mut m = Machine {
        view: &mut View::default(),
        scope: None,
        jobs: Vec::new(),
        channels: Vec::new(),
        words: &[],
        failure: None,
        stage_site: None,
        storage: &mut Store::default(),
        output: Default::default(),
        steps: 100,
        bytes: 0,
        image_work: 4 * 256 * 256 * 4,
    };
    let mut slots = vec![Some(input[0].clone())];
    m.run(&program.instructions, &mut slots, 0, 0, None)
        .unwrap();
    assert_eq!(m.image_work, 0);
    let Some(Value::Image(result)) = &slots[program.outputs[0].id] else {
        panic!()
    };
    assert_eq!(result.red(0, 0), Ok(0));
    let Value::Image(original) = &input[0] else {
        panic!()
    };
    assert_eq!(original.red(0, 0), Ok(255));
}

#[test]
fn cancelled_sends_and_workers_release_slots_and_snapshot_owners() {
    let text = Rc::new("hello".to_owned());
    let stack = [Value::Owned(text.clone())];
    for _ in 0..3 {
        let code = submission(": echo ( String -- String ) ; ' echo spawn channel \"two\" string send swap close join close", &[Type::String]).unwrap();
        assert_eq!(
            execute(&code, &stack),
            Err("channel receiver closed during send")
        );
        assert_eq!(Rc::strong_count(&text), 2);
        assert_eq!(tasks::outstanding(), (0, 0));
        assert_eq!(
            run("1 channel close recv swap close"),
            Ok(vec![Value::Int(1)])
        );
        assert_eq!(tasks::outstanding(), (0, 0));
    }
}

#[test]
fn assertion_transactions_always_discard_effects() {
    let mut session = crate::repl::Session::default();
    session.submit("3 variable n 1 buffer: data 42").unwrap();
    session.submit("9 n !").unwrap();
    assert_eq!(
        session
            .feed("test: writes T{ 1 n ! 65 emit n @ ->")
            .unwrap(),
        None
    );
    let summary = session.feed("1 }T T{ n @ -> 9 }T T{ data take-buffer &mut 0 7 b! data ! -> }T T{ data take-buffer & 0 b@ nip -> 0 }T ;").unwrap().unwrap();
    assert_eq!(summary, "4 passed, 0 failed");
    assert!(session.take_output().is_empty());
    let msg = session
        .submit("test: bad T{ 4 n ! 1 2 -> 2 1 }T ;")
        .unwrap_err();
    assert!(msg.contains("expected [2, 1], actual [1, 2]"), "{msg}");
    assert_eq!(session.submit("n @").unwrap(), "[ 42, 9 ]");
    assert!(
        session
            .submit("test: wrong T{ 2 -> 1 0 / }T ;")
            .unwrap_err()
            .contains("expected expression trapped")
    );
    assert_eq!(
        session
            .submit("test: budget T{ BEGIN 0 UNTIL -> trap }T T{ 1 0 / -> trap }T ;")
            .unwrap(),
        "2 passed, 0 failed"
    );
    assert!(
        session
            .submit("test: false T{ 1 -> trap }T ;")
            .unwrap_err()
            .contains("expected trap, actual [1]")
    );
}

#[test]
fn prompt_test_does_not_run_cases_loaded_from_an_editor_file() {
    let mut s = crate::repl::Session::default();
    s.run(": answer ( -- i32 ) 42 ; test: parked T{ answer -> 0 }T ;")
        .unwrap();
    assert_eq!(
        s.submit("test: current T{ answer -> 42 }T ;").unwrap(),
        "1 passed, 0 failed"
    );
}

#[test]
fn contract_checks_precede_publication_and_keep_both_sites() {
    let mut s = crate::repl::Session::default();
    s.submit("7 variable cell : guarded ( x i32 -- r i32 ) requires{ x 0> } ensures{ r x = } 9 cell ! 65 emit 1+ ; : wrapper ( i32 -- i32 ) guarded ; 42").unwrap();
    for (input, which) in [
        ("0 guarded", "requires{"),
        ("4 ' guarded execute", "ensures{"),
        ("4 wrapper", "ensures{"),
    ] {
        let message = s.submit(input).unwrap_err();
        assert!(
            message.contains(which) && message.contains("called here"),
            "{message}"
        );
        assert_eq!(s.take_output(), "");
    }
    assert_eq!(s.submit("cell @").unwrap(), "[ 42, 7 ]");
    run(": dec ( x i32 -- r i32 ) ensures{ x 3 = r 0= and } begin 1- dup 0= until ; 3 dec")
        .unwrap();
    run(": keep ( s String -- r String ) requires{ s len } ensures{ r len } ; \"Hi\" string keep")
        .unwrap();
    assert!(run(": spin ( -- ) requires{ begin 0 until 1 } ; spin").is_err());
}

#[test]
fn laws_use_private_frames_and_preserve_assumptions() {
    let module=crate::check("0 variable n record: Pair ( x i32 y i32 ) ; law: isolated ( p Pair -- i32 ) n @ 0= 1 n ! p Pair.x p Pair.x = and ; law: bad ( v i32 -- i32 ) assume{ v 0> } v 1 < ; law: empty ( v i32 -- i32 ) assume{ v drop 0 } 1 ;").unwrap();
    let report = module.run_tests().unwrap();
    assert_eq!(report.passed, 1);
    assert_eq!(report.failures.len(), 2);
    assert!(report.failures[0].message.contains("reduced [1]"));
    assert!(report.failures[1].message.contains("vacuous"));
}

#[test]
fn shrinking_revisits_record_fields_after_later_changes() {
    let module = crate::check(
        "record: Pair ( a i32 b i32 ) ; law: fields ( p Pair -- i32 ) p Pair.a p Pair.b <= ;",
    )
    .unwrap();
    let report = module.run_tests().unwrap();
    assert!(
        report.failures[0].message.contains("reduced [1, 0]"),
        "{report:?}"
    );
}

#[test]
fn law_discard_threshold_counts_real_batches() {
    let module = crate::check("law: limit ( n i32 -- i32 ) assume{ n } 1 ;").unwrap();
    let law = &module.laws()[0];
    for count in [230, 231, 256] {
        let report = module
            .compare_seeded(42, |id, rows| {
                let predicate = Some(id) == law.assumption;
                assert_eq!(rows.len(), if predicate { 256 } else { 256 - count });
                Ok((0..rows.len())
                    .map(|i| crate::Observation::Stack(vec![i32::from(!predicate || i >= count)]))
                    .collect())
            })
            .unwrap();
        assert_eq!(report.passed, usize::from(count == 230));
        assert!(report.summary().contains(&format!("{count} discarded")));
    }
}
