use kforth::{check, repl::Session};

const OUTCOME: &str = "enum: Outcome Ok ( i32 ) Empty ( ) ;";

#[test]
fn checker_rejects_incomplete_or_ill_typed_consumers() {
    for (definition, message) in [
        (
            ": bad ( Outcome -- i32 ) MATCH WHEN Outcome.Ok ENDMATCH ;",
            "missing WHEN for Empty",
        ),
        (
            ": bad ( Outcome -- i32 ) MATCH WHEN Outcome.Ok WHEN outcome.OK WHEN Outcome.Empty 0 ENDMATCH ;",
            "duplicate WHEN",
        ),
        (
            "enum: Other Empty ( ) ; : bad ( Outcome -- i32 ) MATCH WHEN Outcome.Ok WHEN Other.Empty 0 ENDMATCH ;",
            "one enum",
        ),
        (
            ": bad ( Outcome -- i32 ) MATCH WHEN Outcome.Ok WHEN Outcome.Empty ENDMATCH ;",
            "MATCH arms",
        ),
        (
            ": bad ( Outcome -- ) MATCH WHEN Outcome.Ok >r WHEN Outcome.Empty ENDMATCH ;",
            "return stack",
        ),
        (": bad ( Outcome -- ) Outcome.* ;", "unknown variant"),
        (": bad ( -- Outcome ) Outcome ;", "variant constructor"),
        (
            ": bad ( -- Outcome ) \"x\" string Outcome.Ok ;",
            "expected i32",
        ),
        (": Outcome.ok ( -- i32 ) 1 ;", "conflicts"),
        ("enum: Loan Ref ( &String ) ;", "expected type"),
        (
            "enum: Duplicates X ( ) x ( i32 ) ;",
            "duplicate enum variant",
        ),
        ("law: inputs ( x Outcome -- i32 ) true ;", "law inputs"),
        (
            ": bad ( String Outcome -- String ) swap & >r swap MATCH WHEN Outcome.Ok drop r> drop WHEN Outcome.Empty ENDMATCH ;",
            "different live loans",
        ),
    ] {
        let error = check(&format!("{OUTCOME} {definition}")).unwrap_err();
        assert!(error.message.contains(message), "{definition}: {error:?}");
    }
}

#[test]
fn prompt_preserves_the_active_payload_and_reports_the_variant_by_name() {
    let mut session = Session::default();
    session
        .submit("enum: Reply Text ( String ) Empty ( ) ;")
        .unwrap();
    session
        .submit(
            ": size ( Reply -- i32 ) MATCH WHEN Reply.Empty 0 WHEN Reply.Text & len nip ENDMATCH ;",
        )
        .unwrap();
    assert!(
        session
            .submit("see Reply.Text")
            .unwrap()
            .contains("String -- Reply")
    );
    assert_eq!(
        session.submit("42 \"abc\" string Reply.Text").unwrap(),
        "[ 42, Reply.Text(\"abc\") ]"
    );
    for (program, message) in [
        ("dup", "owned Reply"),
        ("& >r size", "borrowed Reply"),
        ("MATCH WHEN Reply.Empty 0 ENDMATCH", "missing WHEN"),
    ] {
        assert!(session.submit(program).unwrap_err().contains(message));
    }
    assert_eq!(
        session.submit("size Reply.Empty size").unwrap(),
        "[ 42, 3, 0 ]"
    );
    assert!(
        session
            .submit("Reply.Empty dup")
            .unwrap_err()
            .contains("owned Reply")
    );
}

#[test]
fn copied_enum_and_qualified_constructors_survive_calls_and_joins() {
    let mut session = Session::default();
    session
        .submit("module: M pub enum: N Z ( ) I ( i32 ) ; ;module use: M")
        .unwrap();
    session
        .submit(": read ( N -- i32 ) match when M::N.Z 0 when N.I endmatch ;")
        .unwrap();
    assert_eq!(
        session.submit("12 N.I dup read swap read +").unwrap(),
        "[ 24 ]"
    );
    session.submit(": match ( i32 -- i32 ) 1+ ;").unwrap();
    assert_eq!(session.submit("match").unwrap(), "[ 25 ]");
}

#[test]
fn owned_payload_has_a_runnable_witness_and_an_explicit_direct_wasm_boundary() {
    let source = include_str!("../docs/learning/tagged-reply.kf");
    assert_eq!(Session::default().run(source).unwrap(), "[ 3 ]");
    let module = check(source).unwrap();
    assert!(
        kforth::backend::emit_wasm_tests(&module)
            .unwrap_err()
            .contains("owned enum payloads")
    );
}

#[test]
fn emitted_enum_types_bring_in_their_payload_definitions() {
    use kforth::backend::{Target, emit};
    let module =
        check("enum: Media Empty ( ) Pixels ( Image ) Bytes ( Buffer ) ; : main ( -- i32 ) 42 ;")
            .unwrap();
    let source = emit(&module, Target::Native).unwrap().source;
    assert!(source.contains("mod image {"));
    assert!(source.contains("V2(Buffer)"));
}
