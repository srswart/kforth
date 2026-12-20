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
