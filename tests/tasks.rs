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
