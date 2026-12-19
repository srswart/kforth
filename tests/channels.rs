use kforth::repl::Session;

#[test]
fn a_capacity_one_channel_moves_owned_messages_in_order() {
    let mut s = Session::default();
    let result = s
        .submit(
            r#""first" string channel "second" string send >r
        recv swap r> join close recv swap close"#,
        )
        .unwrap();
    assert_eq!(result, r#"[ String("first"), String("second") ]"#);
    let mut s = Session::default();
    let result = s
        .submit(
            ": square ( i32 -- i32 ) dup * ;
        10 ' square spawn channel 20 ' square spawn send >r
        recv swap r> join close recv swap close -",
        )
        .unwrap();
    assert_eq!(result, "[ -300 ]");
    assert_eq!(
        s.submit("1 channel >r recv drop r> 2 send join close recv swap close")
            .unwrap(),
        "[ -300, 2 ]"
    );
}

#[test]
fn closed_and_blocked_channels_recover_without_leaving_work() {
    let mut s = Session::default();
    s.submit("99").unwrap();
    for _ in 0..3 {
        for (body, message) in [
            ("1 channel 2 send join close close", "deadlock"),
            ("1 channel 2 send swap close join close", "closed"),
            ("1 channel close recv drop recv drop close", "closed"),
            (
                "1 channel >r recv drop recv drop close r> close",
                "deadlock",
            ),
            (
                "1 channel 2 send 1 0 / drop join close close",
                "division by zero",
            ),
            ("1 channel swap close 2 send join close", "closed"),
        ] {
            let error = s.submit(body).unwrap_err();
            assert!(error.contains(message), "{body}: {error}");
        }
        assert_eq!(
            s.submit("7 channel close recv swap close drop").unwrap(),
            "[ 99 ]"
        );
    }
}

#[test]
fn channel_types_preserve_linearity_and_loan_checks() {
    for (body, message) in [
        ("1 channel \"x\" string send", "expected i32"),
        ("1 channel dup", "copy"),
        ("1 channel close drop", "drop"),
        ("1 channel close", "escape"),
        ("\"x\" string & channel", "transfer"),
        ("\"x\" string & swap channel", "borrowed"),
        ("\"x\" string channel \"y\" string send send", "sender"),
        ("1 channel 2 send drop", "drop"),
        ("1 channel close recv swap close close", "endpoint"),
    ] {
        let error = Session::default().submit(body).unwrap_err();
        assert!(error.contains(message), "{body}: {error}");
    }
}
