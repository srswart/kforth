use kforth::{
    backend::{self, Target},
    check,
    repl::Session,
};

#[test]
fn registration_checks_the_token_and_the_control_before_execution() {
    check(": tick ( i32 -- ) ui-label text! ; : bind ( -- ) ui-button ' tick on-click ;").unwrap();
    for (src, message) in [
        (
            ": f ( i32 -- i32 ) ; : bind ( -- ) ui-button ' f on-click ;",
            "( i32 -- )",
        ),
        (
            ": f ( -- ) ; : bind ( -- ) ui-button ' f on-click ;",
            "( i32 -- )",
        ),
        (
            ": f ( i32 -- ) drop ; : bind ( -- ) ui-label ' f on-click ;",
            "Button",
        ),
        (": bad ( -- ) ui-button 0 on-click ;", "execution token"),
        (": bad ( -- ) ui-label ;", "escape"),
        (": bad ( -- ) ui-button channel close close ;", "transfer"),
        (
            ": f ( i32 -- i32 ) dup ui-label text! ; : bad ( i32 -- i32 ) ' f spawn join ;",
            "worker",
        ),
        ("[ 1 ui-label text! 3 ] constant x", "compile time"),
    ] {
        let error = check(src).unwrap_err();
        assert!(error.message.contains(message), "{src}: {error:?}");
    }
    assert!(check("record: Wrapped ( label Label ) ;").is_err());
}

#[test]
fn only_the_interactive_host_can_publish_controls() {
    let code = check(": main ( -- i32 ) 7 ui-label text! 0 ;").unwrap();
    for target in [Target::Native, Target::Wasm, Target::Wasi] {
        assert!(
            backend::emit(&code, target)
                .unwrap_err()
                .contains("browser session")
        );
    }
    assert!(
        Session::default()
            .submit("7 ui-label text!")
            .unwrap_err()
            .contains("unavailable")
    );
}

use kforth::bindings::ui::{Controls, Event, Handler};

fn browser() -> Session {
    let mut session = Session::default();
    session.set_controls(Controls {
        button: true,
        label: true,
        canvas: true,
    });
    session
}

#[test]
fn click_keeps_the_bound_target_and_does_not_leak_the_event() {
    let mut s = browser();
    s.run("module: A pub : tick ( i32 -- ) ui-label text! ; ;module use: A ui-button ' tick on-click 77").unwrap();
    s.submit(": tick ( i32 -- ) 10 + ui-label text! ;").unwrap();
    s.deliver(Event::Click).unwrap();
    assert_eq!(s.view().label.as_deref(), Some("1"));
    assert_eq!(s.submit(".s").unwrap(), "[ 77 ]");
    s.submit("ui-button ' tick on-click").unwrap();
    s.deliver(Event::Click).unwrap();
    assert_eq!(s.view().label.as_deref(), Some("11"));
    s.submit("reset").unwrap();
    assert!(s.deliver(Event::Click).is_err());
    assert_eq!(s.view().label, None);
}

#[test]
fn effects_and_registrations_share_the_storage_transaction() {
    let mut s = browser();
    s.run(
        r#"3 variable n : fail ( i32 -- ) n ! 65 emit "lost" ui-label text! 1 0 / drop ;
        "safe" string ui-label text! ui-button ' fail on-click 42"#,
    )
    .unwrap();
    for _ in 0..2 {
        assert!(
            s.deliver(Event::Click)
                .unwrap_err()
                .contains("division by zero")
        );
        assert_eq!(s.take_output(), "");
        assert_eq!(s.view().label.as_deref(), Some("safe"));
        assert_eq!(s.submit("n @").unwrap(), "[ 42, 3 ]");
        s.submit("drop").unwrap();
    }
    assert!(s.run("0 ui-label text! 1 0 /").is_err());
    assert!(s.view().listens(Handler::Click));
    assert!(
        s.submit(&format!("\"{}\" ui-label text!", "é".repeat(129)))
            .unwrap_err()
            .contains("256")
    );
    assert!(
        s.submit("65 begin dup ui-label text! 1- dup 0= until drop")
            .unwrap_err()
            .contains("control budget")
    );
    assert_eq!(s.view().label.as_deref(), Some("safe"));
    s.run("6").unwrap();
    assert!(!s.view().listens(Handler::Click));
}

#[test]
fn canvas_checks_coordinates_handlers_and_control_kinds() {
    check(": draw ( i32 i32 -- ) ui-canvas marker! ; : bind ( -- ) ui-canvas ' draw on-point ;")
        .unwrap();
    for (src, message) in [
        (
            ": f ( i32 -- ) drop ; : b ( -- ) ui-canvas ' f on-point ;",
            "( i32 i32 -- )",
        ),
        (
            ": f ( i32 i32 -- ) 2drop ; : b ( -- ) ui-button ' f on-point ;",
            "Canvas",
        ),
        (": bad ( -- ) 1 2 ui-label marker! ;", "Canvas"),
        (": bad ( -- ) 1 ui-canvas text! ;", "Button or Label"),
        (": bad ( -- ) ui-canvas ;", "escape"),
    ] {
        let error = check(src).unwrap_err();
        assert!(error.message.contains(message), "{src}: {error:?}");
    }
}

#[test]
fn failed_pointer_events_preserve_the_last_complete_frame() {
    let mut s = browser();
    s.run("0 variable n : move ( i32 i32 -- ) dup n ! dup ui-label text! 0 0 ui-canvas marker! swap 1+ swap ui-canvas marker! ; ui-canvas ' move on-point 81").unwrap();
    s.deliver(Event::Point(2, 7)).unwrap();
    for event in [
        Event::Point(23, 4),
        Event::Point(-1, 2),
        Event::Point(1, 12),
    ] {
        assert!(s.deliver(event).unwrap_err().contains("outside"));
        assert_eq!(s.view().marker, Some([3, 7]));
        assert_eq!(s.view().label.as_deref(), Some("7"));
        assert_eq!(s.submit("n @").unwrap(), "[ 81, 7 ]");
        s.submit("drop").unwrap();
    }
    assert!(
        s.submit("65 begin 1 2 ui-canvas marker! 1- dup 0= until drop")
            .unwrap_err()
            .contains("control budget")
    );
    assert_eq!(s.view().marker, Some([3, 7]));
    s.submit("reset").unwrap();
    assert_eq!(s.view().marker, None);
    assert!(s.deliver(Event::Point(2, 7)).is_err());
}
