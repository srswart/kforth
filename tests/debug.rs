use kforth::{
    debug::{Action, Debugger, File, Location, Snapshot, Stack},
    repl::Session,
    syntax::Type,
};

fn values(stack: &Stack) -> Vec<&str> {
    stack.items.iter().map(|v| v.display.as_str()).collect()
}

fn trace(session: &mut Session, source: &str) -> (String, Vec<Snapshot>) {
    let mut stops = vec![];
    let result = session
        .debug(source, &mut |s: &Snapshot| {
            stops.push(s.clone());
            Action::Into
        })
        .unwrap();
    (result, stops)
}

#[test]
fn two_stacks_follow_source_even_when_the_slot_does_not_move() {
    let input = "9 4 >r 2 + r> *";
    let mut session = Session::default();
    let (result, stops) = trace(&mut session, input);
    assert_eq!(result, "[ 44 ]");
    let expected = [
        ("9", vec![], vec![]),
        ("4", vec!["9"], vec![]),
        (">r", vec!["9", "4"], vec![]),
        ("2", vec!["9"], vec!["4"]),
        ("+", vec!["9", "2"], vec!["4"]),
        ("r>", vec!["11"], vec!["4"]),
        ("*", vec!["11", "4"], vec![]),
    ];
    assert_eq!(stops.len(), expected.len());
    for (i, (s, (token, data, saved))) in stops.iter().zip(expected).enumerate() {
        let frame = s.active();
        assert_eq!(&input[frame.at.span.clone()], token);
        assert_eq!(frame.at.file, File::Input);
        assert_eq!(values(&frame.data), data);
        assert_eq!(values(&frame.returns), saved);
        assert_eq!(s.remaining, 100_000 - i);
    }
    assert_eq!(
        stops[2].active().data.items[1].slot,
        stops[3].active().returns.items[0].slot
    );
}

#[test]
fn into_over_and_out_keep_the_callers_prefix_and_private_return_stack() {
    let mut session = Session::default();
    session
        .submit(": twice ( i32 -- i32 ) dup + ; : outer ( i32 -- i32 ) 7 >r twice r> + ;")
        .unwrap();
    let mut events = vec![];
    let result = session
        .debug("9 4 outer twice +", &mut |s: &Snapshot| {
            let f = s.active();
            events.push((f.word.clone(), f.at.token.clone()));
            match (s.frames.len(), f.at.token.as_str()) {
                (3, "dup") => {
                    assert_eq!(f.at.file, File::Dictionary);
                    assert_eq!(values(&s.frames[0].data), ["9"]);
                    assert_eq!(values(&s.frames[1].returns), ["7"]);
                    assert_eq!(values(&f.data), ["4"]);
                    assert_eq!(f.returns.total, 0);
                    Action::Out
                }
                (1, "twice") => Action::Over,
                _ => Action::Into,
            }
        })
        .unwrap();
    assert_eq!(result, "[ 39 ]");
    let tokens: Vec<_> = events.iter().map(|(_, token)| token.as_str()).collect();
    assert_eq!(
        tokens,
        [
            "9", "4", "outer", "7", ">r", "twice", "dup", "r>", "+", "twice", "+"
        ]
    );
    assert_eq!(events[6].0, "twice");
}

#[test]
fn inspecting_a_loan_does_not_copy_the_owner_or_extend_the_loan() {
    let mut session = Session::default();
    let input = "\"café\" string &mut \"!\" push & len nip";
    let (result, stops) = trace(&mut session, input);
    assert_eq!(result, Session::default().submit(input).unwrap());
    for (at, exclusive) in [("push", true), ("len", false)] {
        let f = stops
            .iter()
            .find(|s| s.active().at.token == at)
            .unwrap()
            .active();
        let v = &f.data.items;
        assert_eq!(v[1].owner, Some(v[0].slot));
        assert_eq!(matches!(v[1].ty, Type::Exclusive(_)), exclusive);
        assert_eq!(
            v[0].display,
            if exclusive { "\"café\"" } else { "\"café!\"" }
        );
    }
    assert_eq!(result, "[ 6 ]");
}

#[test]
fn abort_discards_tentative_storage_definitions_stack_and_output() {
    let mut session = Session::default();
    session.submit("3 variable count-x 77").unwrap();
    let program = "5 constant temp-x 9 count-x ! 65 emit temp-x 1+";
    let result = session.debug(program, &mut |s: &Snapshot| {
        if s.active().at.token == "temp-x" {
            assert_eq!(s.storage[0].value, Some(9));
            assert_eq!(s.output, "A");
            Action::Abort
        } else {
            Action::Into
        }
    });
    assert_eq!(result.unwrap_err(), "debug session aborted");
    assert_eq!(session.take_output(), "");
    assert_eq!(session.storage()[0].value, Some(3));
    assert!(session.submit("temp-x").is_err());
    assert_eq!(session.submit(".s").unwrap(), "[ 77 ]");
    let (value, _) = trace(&mut session, program);
    assert_eq!(value, "[ 77, 6 ]");
    assert_eq!(session.take_output(), "A");
    assert_eq!(session.storage()[0].value, Some(9));
}

#[test]
fn checked_code_only_and_a_single_budget_across_the_loop() {
    let mut session = Session::default();
    session.submit("77").unwrap();
    let mut count = 0;
    let mut step = |_: &Snapshot| {
        count += 1;
        Action::Into
    };
    assert!(session.debug("\"x\" string dup", &mut step).is_err());
    let input = "20000 BEGIN dup 0> WHILE 1- REPEAT";
    let failure = session.debug(input, &mut step).unwrap_err();
    assert_eq!(count, 100_000);
    assert_eq!(failure, session.submit(input).unwrap_err());
    assert!(failure.contains("instruction budget"));
    assert_eq!(session.submit(".s").unwrap(), "[ 77 ]");
}

#[test]
fn generated_calls_keep_invocation_and_template_locations() {
    let source = include_str!("fixtures/generated.kf");
    let mut stops = vec![];
    let mut session = Session::default();
    let result = session
        .debug_run(source, &mut |s: &Snapshot| {
            stops.push(s.clone());
            Action::Into
        })
        .unwrap();
    assert_eq!(stops[0].active().word, "main");
    let f = stops
        .iter()
        .map(Snapshot::active)
        .find(|f| f.word == "add-two" && f.at.token == "+")
        .unwrap();
    let generated = f.generated.as_ref().unwrap();
    assert_eq!(&source[generated.invocation.span.clone()], "add-two");
    assert_eq!(&source[generated.definition.span.clone()], "adder");
    assert_eq!(&source[generated.argument.span.clone()], "2");
    assert_eq!(result, Session::default().run(source).unwrap());
}

#[test]
fn a_running_client_can_request_a_pause_at_a_join_without_consuming_the_job() {
    #[derive(Default)]
    struct Client(Vec<String>);
    impl Debugger for Client {
        fn pause_requested(&mut self, at: &Location) -> bool {
            at.token == "join"
        }
        fn stopped(&mut self, s: &Snapshot) -> Action {
            let f = s.active();
            self.0.push(f.at.token.clone());
            if f.at.token == "join" {
                assert_eq!(s.frames.len(), 1);
                assert!(matches!(f.data.items[0].ty, Type::Task(_)));
            }
            Action::Continue
        }
    }
    let mut client = Client::default();
    let input = ": square ( i32 -- i32 ) dup * ; 7 ' square spawn join 1+";
    assert_eq!(
        Session::default().debug(input, &mut client).unwrap(),
        "[ 50 ]"
    );
    assert_eq!(client.0, ["7", "join"]);
}

#[test]
fn branch_merges_and_parallel_loop_moves_preserve_both_orders() {
    for (flag, n) in [(1, "5"), (0, "7")] {
        let input = format!("42 {flag} IF 5 >r ELSE 7 >r THEN depth r> +");
        let (result, stops) = trace(&mut Session::default(), &input);
        let at = stops
            .iter()
            .find(|s| s.active().at.token == "depth")
            .unwrap()
            .active();
        assert_eq!(values(&at.data), ["42"]);
        assert_eq!(values(&at.returns), [n]);
        assert_eq!(result, Session::default().submit(&input).unwrap());
    }
    let input = "10 20 3 >r BEGIN swap r> 1- dup >r 0= UNTIL r> drop";
    let (result, stops) = trace(&mut Session::default(), input);
    assert_eq!(result, "[ 20, 10 ]");
    let pairs: Vec<_> = stops
        .iter()
        .map(Snapshot::active)
        .filter(|f| f.at.token == "swap")
        .map(|f| (values(&f.data), values(&f.returns)))
        .collect();
    assert_eq!(
        pairs,
        [
            (vec!["10", "20"], vec!["3"]),
            (vec!["20", "10"], vec!["2"]),
            (vec!["10", "20"], vec!["1"])
        ]
    );
    assert_eq!(
        stops
            .iter()
            .filter(|s| s.active().at.token == "UNTIL")
            .count(),
        3
    );
}

#[test]
fn source_stops_match_normal_runs_for_composite_values_and_compiler_words() {
    for source in [
        include_str!("../examples/guard.kf"),
        include_str!("../examples/generics.kf"),
        include_str!("../examples/loops.kf"),
        include_str!("../examples/storage.kf"),
        include_str!("../examples/metaprogramming.kf"),
        include_str!("fixtures/recipe.kf"),
        include_str!("../examples/tasks.kf"),
    ] {
        let mut expected = Session::default();
        let expected_result = expected.run(source).unwrap();
        let mut actual = Session::default();
        let mut inlined = 0;
        let actual_result = actual
            .debug_run(source, &mut |s: &Snapshot| {
                let f = s.active();
                if f.at.file == File::Input {
                    assert_eq!(&source[f.at.span.clone()], f.at.token);
                }
                if f.at.token == "finish!" {
                    inlined += 1;
                }
                Action::Into
            })
            .unwrap();
        if source.contains("finish!") {
            assert_eq!(inlined, 1);
        }
        assert_eq!(actual_result, expected_result);
        assert_eq!(actual.take_output(), expected.take_output());
        assert_eq!(actual.storage(), expected.storage());
    }
}

#[test]
fn snapshots_bound_stack_windows_storage_and_utf8_previews() {
    let declarations: String = (0..40).map(|i| format!("{i} variable n{i} ")).collect();
    let values: String = (0..40).map(|i| format!("{i} ")).collect();
    let text = "🦀".repeat(2000);
    let input = format!("{declarations}{values}\"{text}\" string & len nip");
    let (_, stops) = trace(&mut Session::default(), &input);
    let stop = stops.iter().find(|s| s.active().at.token == "len").unwrap();
    let data = &stop.active().data;
    assert_eq!(data.total, 42);
    assert_eq!(data.items.len(), kforth::debug::WINDOW);
    assert_eq!(data.items[0].display, "10");
    assert!(data.items[30].display.contains('…'));
    assert!(data.items[30].display.len() < 400);
    assert_eq!(stop.storage_total, 40);
    assert_eq!(stop.storage.len(), kforth::debug::WINDOW);
    assert_eq!(stop.storage[31].value, Some(31));
}

#[test]
fn inspecting_a_vacant_buffer_then_trapping_does_not_commit_a_write() {
    let mut s = Session::default();
    s.submit("2 buffer: bytes-x 88").unwrap();
    let before = s.storage();
    let mut vacant = false;
    let mut written = false;
    let code = "bytes-x take-buffer &mut 0 42 b! bytes-x ! 65 emit 1 0 /";
    let msg = s
        .debug(code, &mut |stop: &Snapshot| {
            let entry = &stop.storage[0];
            vacant |= entry.length.is_none();
            written |= entry.preview == [42, 0];
            Action::Into
        })
        .unwrap_err();
    assert!(vacant && written && msg.contains("division by zero"));
    assert_eq!(s.storage(), before);
    assert_eq!(s.take_output(), "");
    assert_eq!(s.submit(".s").unwrap(), "[ 88 ]");
    assert!(
        s.debug_run(include_str!("../examples/guard.kf"), &mut |_: &Snapshot| {
            Action::Abort
        })
        .is_err()
    );
    assert_eq!(s.storage(), before);
    assert_eq!(s.submit(".s").unwrap(), "[ 88 ]");
}

#[test]
fn a_host_checking_another_session_cannot_reset_the_running_budget() {
    let mut ticks = vec![];
    let mut s = Session::default();
    let result = s
        .debug("4 5 +", &mut |stop: &Snapshot| {
            ticks.push(stop.remaining);
            Session::default().submit("6 7 * 1+").unwrap();
            Action::Into
        })
        .unwrap();
    assert_eq!(ticks, [100000, 99999, 99998]);
    assert_eq!(result, "[ 9 ]");
}

#[test]
fn retained_templates_standard_words_and_returns_have_distinct_source_sites() {
    let mut session = Session::default();
    let dictionary = "define: adder ( i32 -- i32 ) param + ;";
    session.submit(dictionary).unwrap();
    let input = "2 make adder add-two 5 add-two 2 spaces";
    let (result, stops) = trace(&mut session, input);
    assert_eq!(result, "[ 7 ]");
    let frames: Vec<_> = stops
        .iter()
        .map(Snapshot::active)
        .filter(|f| f.word == "add-two")
        .collect();
    assert_eq!(frames[0].at.file, File::Input);
    assert_eq!(frames[1].at.file, File::Dictionary);
    assert_eq!(&dictionary[frames[1].at.span.clone()], "+");
    let origin = frames[0].generated.as_ref().unwrap();
    assert_eq!(origin.definition.file, File::Dictionary);
    assert_eq!(origin.invocation.file, File::Input);
    assert!(
        stops
            .iter()
            .any(|s| s.active().word == "space" && s.active().at.file == File::Standard)
    );
    assert_eq!(session.take_output(), "  ");
}

#[test]
fn worker_charges_can_exhaust_the_shared_budget_before_the_parent_counter() {
    let input =
        ": square ( i32 -- i32 ) dup * ; 4 ' square spawn join 20000 BEGIN dup 0> WHILE 1- REPEAT";
    let mut count = 0;
    let mut last = None;
    let err = Session::default()
        .debug(input, &mut |stop: &Snapshot| {
            count += 1;
            last = Some(stop.remaining);
            Action::Into
        })
        .unwrap_err();
    assert_eq!(err, Session::default().submit(input).unwrap_err());
    assert_eq!(last, Some(1));
    assert_eq!(count, 99_998);
}

#[test]
fn keeping_detached_snapshots_does_not_charge_copy_on_write() {
    let input = format!(
        "\"{}\" string 90 >r BEGIN &mut \"!\" push r> 1- dup >r 0= UNTIL r> drop & len nip",
        "x".repeat(49152)
    );
    let (result, stops) = trace(&mut Session::default(), &input);
    assert_eq!(result, Session::default().submit(&input).unwrap());
    assert_eq!(result, "[ 49242 ]");
    assert_eq!(
        stops
            .iter()
            .filter(|s| s.active().at.token == "push")
            .count(),
        90
    );
}

#[test]
fn stepping_contracts_keeps_private_slots_out_of_the_body_stack() {
    let src = ": step ( x i32 -- r i32 ) requires{ x 0> } ensures{ r x > } 1+ ; 4 step";
    let (result, stops) = trace(&mut Session::default(), src);
    assert_eq!(result, "[ 5 ]");
    for (token, want) in [("0>", vec!["4"]), ("1+", vec!["4"]), (">", vec!["5", "4"])] {
        let frame = stops
            .iter()
            .map(|s| s.active())
            .find(|f| &src[f.at.span.clone()] == token)
            .unwrap();
        assert_eq!(values(&frame.data), want, "at {token}");
    }
}
