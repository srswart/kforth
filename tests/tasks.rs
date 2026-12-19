use kforth::check;

#[test]
fn worker_transfer_is_independent_of_copy_permission() {
    let defs = "record: Note ( text String ) ; record: Pack ( note Note ) ;
        generic: keep-it ( T -- T ) ;
        : echo ( Pack -- Pack ) keep-it ;";
    check(&format!("{defs} : ok ( Pack -- Pack ) ' echo spawn join ;")).unwrap();
    let e = check(&format!(
        "{defs} : bad ( Pack -- Pack ) & swap ' echo spawn join nip ;"
    ))
    .unwrap_err();
    assert!(e.message.contains("borrowed Pack"), "{e:?}");
    for src in [
        "record: Inner ( b Buffer ) ; record: Outer ( i Inner ) ; : echo ( Outer -- Outer ) ; : bad ( Outer -- Outer ) ' echo spawn join ;",
        ": make-it ( i32 -- Buffer ) buffer ; : bad ( i32 -- Buffer ) ' make-it spawn join ;",
    ] {
        let e = check(src).unwrap_err();
        assert!(e.message.contains("transfer"), "{e:?}");
    }
    assert!(check("record: Bad ( slot Cell<i32> ) ;").is_err());
}

#[test]
fn worker_targets_follow_real_quotes_including_loop_back_edges() {
    let defs = "module: State 3 variable x : hidden ( -- i32 ) x @ ;
        pub : add-x ( i32 -- i32 ) hidden + ; ;module use: State
        : square ( i32 -- i32 ) dup * ;";
    check(&format!(
        "{defs} : good ( i32 -- i32 ) ' square spawn join ;"
    ))
    .unwrap();
    for body in [
        "' State::add-x",
        "1 if ' square else ' State::add-x then >r r@ r> drop",
        "' square begin drop ' State::add-x 1 until",
        "' State::add-x 1 over nip nip",
    ] {
        let code = format!("{defs} : bad ( i32 -- i32 ) {body} spawn join ;");
        let e = check(&code).unwrap_err();
        assert!(
            e.message.contains("worker") && e.message.contains("hidden"),
            "{e:?}"
        );
    }
    let e = check(": print-it ( i32 -- i32 ) dup . ; : via ( i32 -- i32 ) ' print-it execute ; : bad ( i32 -- i32 ) ' via spawn join ;").unwrap_err();
    assert!(e.message.contains("worker"), "{e:?}");
}

use kforth::repl::Session;

const SQUARE: &str = ": square ( i32 -- i32 ) dup * ;";

#[test]
fn joins_follow_handles_across_frames_branches_and_loops() {
    let mut s = Session::default();
    s.submit(SQUARE).unwrap();
    assert_eq!(
        s.submit("77 10 ' square spawn >r 20 ' square spawn join r> join +")
            .unwrap(),
        "[ 77, 500 ]"
    );
    assert_eq!(
        s.submit("10 ' square spawn 20 ' square spawn join swap join swap -")
            .unwrap(),
        "[ 77, 500, -300 ]"
    );
    s.submit("3 ' square").unwrap();
    assert!(
        s.submit("spawn begin join ' square spawn 1 until join")
            .unwrap()
            .ends_with(", 81 ]")
    );
    assert!(
        s.submit("2 1 if ' square spawn else ' square spawn then join")
            .unwrap()
            .ends_with(", 4 ]")
    );
    s.submit("record: Note ( body String ) ; : text ( Note -- String ) Note.body ;")
        .unwrap();
    assert!(
        s.submit("\"hello\" string Note ' text spawn join & len nip")
            .unwrap()
            .ends_with(", 5 ]")
    );
}

#[test]
fn linear_handles_cannot_escape_or_be_forgotten() {
    let mut s = Session::default();
    s.submit(SQUARE).unwrap();
    for (body, reason) in [
        ("dup join swap join", "copy"),
        (">r r@ r> join", "copy"),
        ("drop", "drop"),
        ("3 nip", "drop"),
        ("1 if join then", "IF arms"),
        ("begin join 1 until", "loop"),
        ("", "escape"),
        ("join join", "requires a task"),
    ] {
        let error = s.submit(&format!("4 ' square spawn {body}")).unwrap_err();
        assert!(error.contains(reason), "{body}: {error}");
    }
    assert!(
        check(&format!("{SQUARE} [ 1 ' square spawn join ] constant x"))
            .unwrap_err()
            .message
            .contains("compile time")
    );
}

#[test]
fn child_fault_and_shared_limits_roll_back_the_whole_scope() {
    let mut s = Session::default();
    s.submit(
        "3 variable x : bad ( i32 -- i32 ) 0 / ; : count ( i32 -- i32 ) begin 1- dup 0= until ; 9",
    )
    .unwrap();
    for _ in 0..3 {
        let e = s
            .submit("5 x ! 65 emit 10000 ' count spawn 1 ' bad spawn join swap join +")
            .unwrap_err();
        assert!(e.contains("division by zero"), "{e}");
        assert_eq!(s.take_output(), "");
        assert_eq!(s.submit("x @").unwrap(), "[ 9, 3 ]");
        s.submit("drop").unwrap();
    }
    let e = s
        .submit("14000 ' count spawn 14000 ' count spawn join swap join +")
        .unwrap_err();
    assert!(e.contains("budget"), "{e}");
    let many = format!("{}{}", "1 ' count spawn ".repeat(9), "join drop ".repeat(9));
    assert!(s.submit(&many).unwrap_err().contains("task limit"));
    assert_eq!(s.submit("42 ' count spawn join").unwrap(), "[ 9, 0 ]");
}

#[test]
fn loop_provenance_and_retained_quotes_cannot_bypass_worker_checks() {
    let mut s = Session::default();
    s.submit("0 variable x : get-x ( i32 -- i32 ) x @ + ; : safe ( i32 -- i32 ) 1+ ;")
        .unwrap();
    // Only the second trip through the loop would try to spawn get-x.
    let error = s
        .submit("' safe begin 1 over spawn join drop drop ' get-x 1 until drop")
        .unwrap_err();
    assert!(error.contains("worker"), "{error}");
    s.submit("1 ' get-x").unwrap();
    assert!(s.submit("spawn join").unwrap_err().contains("worker"));
    assert_eq!(s.submit("execute").unwrap(), "[ 1 ]");
}

#[test]
fn task_snapshot_transfer_budget_counts_both_directions_once() {
    let mut s = Session::default();
    s.submit(": echo ( String -- String ) ;").unwrap();
    s.submit(&format!("\"{}\" string", "a".repeat(32768)))
        .unwrap();
    let pair = "' echo spawn join ";
    assert!(
        s.submit(&(pair.repeat(16) + "& len nip"))
            .unwrap()
            .contains("32768")
    );
    s.submit("drop").unwrap();
    s.submit(&format!("\"{}\" string", "b".repeat(32768)))
        .unwrap();
    assert!(
        s.submit(&pair.repeat(17))
            .unwrap_err()
            .contains("transfer budget")
    );
    assert_eq!(
        s.submit("' echo spawn join & len nip").unwrap(),
        "[ 32768 ]"
    );
}
