use kforth::{check, repl::Session};

#[test]
fn declarations_are_typed_and_respect_source_order() {
    for (code, at, reason) in [
        ("3 variable n \"hello\" n !", "!", "expected i32"),
        ("3 variable n sample & n !", "!", "expected i32"),
        ("7 constant n 3 n !", "!", "Cell"),
        ("7 constant n n @", "@", "Cell"),
        ("42 0 !", "!", "Cell"),
        ("3 variable n n 1+", "1+", "expected i32"),
        ("3 variable n 2 constant N", "N", "duplicate"),
        (
            ": old ( -- i32 ) future @ ; 1 variable future",
            "future",
            "forward",
        ),
        ("1 variable SPACES", "SPACES", "standard library"),
        ("2 variable then", "then", "reserved"),
        ("7 variable main", "main", "main"),
        ("1 variable @", "@", "reserved"),
    ] {
        let e = Session::default().submit(code).unwrap_err();
        assert!(
            e.contains(&format!("at `{at}`")) && e.contains(reason),
            "{code}: {e}"
        );
    }
    let file = "7 constant bonus\n: bad ( -- ) 3 bonus ! ;";
    let e = check(file).unwrap_err();
    assert_eq!(&file[e.span.clone()], "!");
    assert!(e.render("cells", file).starts_with("cells:2:22:"));
}

#[test]
fn integer_cells_are_local_to_a_session_and_never_forged() {
    let mut s = Session::default();
    assert_eq!(s.run(include_str!("fixtures/cells.kf")).unwrap(), "[ 10 ]");
    assert_eq!(s.submit("current fixed").unwrap(), "[ 10, 10, 7 ]");
    assert_eq!(s.submit("clear").unwrap(), "[ ]");
    assert_eq!(
        s.submit("88 -5 total ! total @ bonus").unwrap(),
        "[ 88, -5, 7 ]"
    );
    assert_eq!(s.submit("see total").unwrap(), "3 variable total");
    assert_eq!(s.submit("see bonus").unwrap(), "7 constant bonus");
    assert!(s.submit("4 total ! 1 0 /").is_err());
    assert_eq!(s.submit("total @").unwrap(), "[ 88, -5, 7, -5 ]");
    assert_eq!(
        Session::default()
            .run(include_str!("fixtures/cells.kf"))
            .unwrap(),
        "[ 10 ]"
    );
    s.submit("reset").unwrap();
    assert!(s.submit("total").is_err());
    s.submit("1 VaRiAbLe x 2 variable y").unwrap();
    assert_eq!(s.submit("0 IF x ELSE y THEN @").unwrap(), "[ 2 ]");
    assert_eq!(s.submit("x >R 9 R> ! X @").unwrap(), "[ 2, 9 ]");
    assert_eq!(s.submit("7 8 +").unwrap(), "[ 2, 9, 15 ]");
}

#[test]
fn checked_buffer_access_respects_ranges_copying_and_private_types() {
    let mut s = Session::default();
    assert_eq!(s.run(include_str!("fixtures/buffer.kf")).unwrap(), "[ 42 ]");
    s.submit("clear").unwrap();
    assert_eq!(
        s.submit("0 count 3 at 2 at 255 write").unwrap(),
        "[ 0, 42, 0, 255 ]"
    );
    for (source, reason) in [
        ("-1 count", "buffer length"),
        ("1048577 count", "buffer length"),
        ("2147483647 count", "buffer length"),
        ("-1 at", "buffer index"),
        ("4 at", "buffer index"),
        ("0 buffer & 0 b@", "buffer index"),
        ("1 buffer &mut -1 42 b!", "buffer index"),
        ("1 buffer &mut 1 42 b!", "buffer index"),
        ("-1 write", "byte value"),
        ("256 write", "byte value"),
        ("1048576 buffer clone clone clone clone", "buffer work"),
    ] {
        let err = s.submit(source).unwrap_err();
        assert!(err.contains(reason), "{source}: {err}");
        assert_eq!(s.submit(".s").unwrap(), "[ 0, 42, 0, 255 ]");
    }
    assert_eq!(
        s.submit("1048576 count").unwrap(),
        "[ 0, 42, 0, 255, 1048576 ]"
    );
    assert!(
        check("export : escape ( Buffer -- Buffer ) & swap drop ;")
            .unwrap_err()
            .message
            .contains("borrow")
    );
}

#[test]
fn buffer_loans_guard_every_move_and_consume_each_access() {
    let mut s = Session::default();
    for (code, reason) in [
        ("4 buffer dup", "owned Buffer"),
        ("4 buffer >R R@ R>", "owned Buffer"),
        ("4 buffer & 0 4 b!", "expected &mut Buffer"),
        ("4 buffer &mut 0 b@", "expected &Buffer"),
        ("4 buffer & >R drop", "borrowed Buffer"),
        (
            ": give ( Buffer -- Buffer ) ; 4 buffer & >R give",
            "borrowed Buffer",
        ),
        ("4 buffer & >R &mut 0 42 b! R> drop", "borrow"),
        ("4 buffer &mut >R & len R> drop", "borrow"),
        ("4 buffer 0 IF & THEN", "loan"),
        ("4 buffer BEGIN & >R 0 UNTIL", "loan"),
    ] {
        let err = s.submit(code).unwrap_err();
        assert!(err.contains(reason), "{code}: {err}");
    }
    assert_eq!(
        s.submit("4 buffer & >R R> 3 b@ drop &mut 3 42 b! & 3 b@ swap & 2 b@ nip")
            .unwrap(),
        "[ 42, 0 ]"
    );
    s.submit("clear").unwrap();
    assert_eq!(
        s.submit("1 buffer &mut 0 7 b! clone &mut 0 9 b! & 0 b@ nip swap & 0 b@ nip")
            .unwrap(),
        "[ 9, 7 ]"
    );
}

#[test]
fn named_buffers_move_without_copying_and_rollback_as_a_unit() {
    let mut s = Session::default();
    assert_eq!(
        s.run(include_str!("fixtures/retained.kf")).unwrap(),
        "[ 404 ]"
    );
    s.submit("clear").unwrap();
    assert_eq!(s.submit("see data").unwrap(), "4 buffer: data");
    for (source, why) in [
        ("data @", "Cell<i32>"),
        ("2 data !", "expected Buffer"),
        ("data take-buffer & >R data ! R> drop", "borrowed Buffer"),
        ("data take-buffer data take-buffer", "empty"),
        ("65 emit 4 update", "buffer index"),
        ("exceed", "2 MiB"),
        (
            "9 n ! data take-buffer &mut 3 99 b! data ! 1 0 /",
            "division by zero",
        ),
        (
            "data take-buffer data ! 99 n ! BEGIN 0 UNTIL",
            "instruction budget",
        ),
    ] {
        let err = s.submit(source).unwrap_err();
        assert!(err.contains(why), "{source}: {err}");
        assert!(s.take_output().is_empty());
        assert_eq!(s.submit("observe").unwrap(), "[ 404 ]");
        s.submit("clear").unwrap();
    }
    assert!(s.run("1 buffer: temp temp take-buffer & 1 b@").is_err());
    assert!(s.submit("temp").is_err());
    assert_eq!(s.submit("1 update").unwrap(), "[ 505 ]");
    s.submit("clear").unwrap();
    assert_eq!(s.submit("data take-buffer").unwrap(), "[ Buffer(4 bytes) ]");
    assert!(s.submit("data take-buffer").unwrap_err().contains("empty"));
    assert!(s.submit("&mut 3 80 b! & 4 b@").is_err());
    assert_eq!(s.submit("data ! observe").unwrap(), "[ 505 ]");
    assert_eq!(
        s.run("0 buffer: data data take-buffer & len nip").unwrap(),
        "[ 0 ]"
    );
    assert!(s.submit("n").is_err());
    assert!(s.submit("data take-buffer").unwrap_err().contains("empty"));
}

#[test]
fn retained_limits_follow_owners_and_reclaim_capacity() {
    for code in [
        "-1 buffer: bad",
        "1048577 buffer: bad",
        "1048576 buffer: a 1048576 buffer: b 1 buffer: c",
    ] {
        assert!(check(code).unwrap_err().message.contains("buffer"));
    }
    let mut s = Session::default();
    for _ in 0..16 {
        s.submit("1048576 buffer: a 1048576 buffer: b").unwrap();
        s.submit("a take-buffer &mut 0 7 b! a !").unwrap();
        s.submit("a dup take-buffer swap !").unwrap();
        assert!(
            s.submit("a take-buffer &mut 0 8 b! a ! 1 buffer")
                .unwrap_err()
                .contains("2 MiB")
        );
        assert_eq!(s.submit("a take-buffer & 0 b@ swap a !").unwrap(), "[ 7 ]");
        s.submit("a take-buffer").unwrap();
        assert!(s.submit("1 buffer").unwrap_err().contains("2 MiB"));
        s.submit("a !").unwrap();
        s.submit("1 buffer a ! 1048575 buffer").unwrap();
        s.submit("clear").unwrap();
        s.submit("b take-buffer drop 1048576 buffer").unwrap();
        s.submit("reset").unwrap();
    }
}

#[test]
fn inspector_copies_only_a_prefix_and_distinguishes_empty_from_vacant() {
    let mut s = Session::default();
    s.submit("4 constant count 0 variable sum 1048576 buffer: data 0 buffer: empty")
        .unwrap();
    s.submit("10 sum ! data take-buffer &mut 0 7 b! &mut 16 9 b! data !")
        .unwrap();
    let mut rows = s.storage();
    assert_eq!(rows[0].value, Some(4));
    assert_eq!(rows[1].value, Some(10));
    assert_eq!(rows[2].length, Some(1048576));
    assert_eq!(rows[2].preview.len(), 16);
    rows[2].preview[0] = 100;
    s.submit("data take-buffer").unwrap();
    let rows = s.storage();
    assert_eq!(rows[2].length, None);
    assert_eq!(rows[3].length, Some(0));
    assert_eq!(rows[4].preview[0], 7);
    s.submit("reset").unwrap();
    assert!(s.storage().is_empty());
}

#[test]
fn copied_locations_share_slots_and_moving_an_owner_can_leave_a_vacancy() {
    let source = include_str!("fixtures/direct-storage.kf");
    let mut s = Session::default();
    s.submit(source).unwrap();
    assert_eq!(
        s.submit("1 alias 0 alias value").unwrap(),
        "[ -2, 10, -190 ]"
    );
    s.submit("clear").unwrap();
    assert!(s.submit("move").unwrap_err().contains("empty"));
    assert_eq!(s.submit("size remove").unwrap(), "[ 2, 0 ]");
    assert!(s.submit("remove").unwrap_err().contains("empty"));
    assert_eq!(s.submit("transfer peek").unwrap(), "[ 2, 0, 4, 77 ]");
    assert!(s.submit("size").unwrap_err().contains("empty"));
    assert_eq!(
        s.submit("1 replace swap-owners size remove").unwrap(),
        "[ 2, 0, 4, 77, 2, 1 ]"
    );
    kforth::backend::emit_wasm(&check(source).unwrap()).unwrap();
}

#[test]
fn work_and_retention_failures_undo_bytes_cells_and_output() {
    let source = include_str!("fixtures/storage-work.kf");
    let mut s = Session::default();
    s.submit(source).unwrap();
    assert_eq!(s.submit("0 budget").unwrap(), "[ 101 ]");
    assert_eq!(s.take_output(), "1 ");
    for (probe, reason) in [
        ("1 budget", "4 MiB"),
        ("overflow", "2 MiB"),
        ("interrupted", "division by zero"),
    ] {
        assert!(s.submit(probe).unwrap_err().contains(reason));
        assert!(s.take_output().is_empty());
        s.submit("clear").unwrap();
        assert_eq!(s.submit("status").unwrap(), "[ 101 ]");
    }
    assert_eq!(s.submit("fit").unwrap(), "[ 101, 201 ]");
    kforth::backend::emit_wasm(&check(source).unwrap()).unwrap();
}
