use kforth::{check, libraries::assemble, repl::Session};

const BASE: &str = include_str!("../examples/library/base.kf");
const DOUBLE: &str = include_str!("../examples/library/double.kf");
const TRIPLE: &str = include_str!("../examples/library/triple.kf");
const COMBINED: &str = include_str!("../examples/library/combined.kf");
const DIFFERENCE: &str = include_str!("../examples/library/difference.kf");

#[test]
fn supplied_order_does_not_change_the_dictionary_or_duplicate_the_shared_module() {
    let a = assemble(COMBINED, &[TRIPLE, DOUBLE, BASE]).unwrap();
    assert_eq!(a, assemble(COMBINED, &[BASE, TRIPLE, DOUBLE]).unwrap());
    let checked = check(&a).unwrap();
    assert_eq!(
        checked
            .words()
            .iter()
            .filter(|w| w.path == "Base::apply")
            .count(),
        1
    );
    assert_eq!(checked.words().iter().filter(|w| w.exported).count(), 1);
    let mut s = Session::default();
    for (src, result) in [(COMBINED, "[ 20 ]"), (DIFFERENCE, "[ 4 ]")] {
        assert_eq!(
            s.run_with_libraries(src, &[DOUBLE, BASE, TRIPLE]).unwrap(),
            result
        );
        assert!(
            s.submit("4 2 Base::Factor Base::apply")
                .unwrap_err()
                .contains("use:")
        );
        assert_eq!(
            s.submit("use: Base 4 2 Factor apply").unwrap(),
            result.replace(" ]", ", 8 ]")
        );
    }
}

#[test]
fn errors_preserve_tokens_and_publish_no_partial_imports() {
    let mut s = Session::default();
    s.submit(": inc ( i32 -- i32 ) 1+ ; 41 ' inc").unwrap();
    let before = s.submit(".s").unwrap();
    let a = "module: A use: B ;module";
    let b = "module: B use: a ;module";
    for (libs, hint) in [
        (vec![DOUBLE], "Double -> Base"),
        (vec![BASE, "module: base ;module"], "duplicate module"),
        (vec![a, b], "A -> B -> A"),
        (vec![a, "module: B use: C ;module"], "A -> B -> C"),
        (
            vec![BASE, "module: Broken pub : x ( -- i32 ) drop ; ;module"],
            "underflow",
        ),
        (
            vec![BASE, "module: X ;module : injected ( -- ) ;"],
            "one module",
        ),
        (
            vec!["module: Y pub : x ( -- ) ; use: Base ;module", BASE],
            "before",
        ),
        (vec!["module: A use: A ;module"], "A -> A"),
    ] {
        let e = s.run_with_libraries("1", &libs).unwrap_err();
        assert!(e.contains(hint), "{e}");
        assert_eq!(s.submit(".s").unwrap(), before);
        assert!(s.submit("use: Base").is_err());
    }
    assert_eq!(s.submit("execute").unwrap(), "[ 42 ]");
}

#[test]
fn module_headers_respect_string_literals_comments_and_resource_limits() {
    let lib = r#"\ module: Wrong
    module: Words ( use: Missing )
      pub : text ( -- String ) ";module use: Missing" string ;
    ;module \ no trailing newline"#;
    let mut s = Session::default();
    assert_eq!(
        s.run_with_libraries("use: Words text & len nip", &[lib])
            .unwrap(),
        "[ 20 ]"
    );
    assert!(
        s.run_with_libraries("1", &[&format!("{BASE}{}", " ".repeat(65536))])
            .unwrap_err()
            .contains("64 KiB")
    );
    assert_eq!(s.submit("text & len nip").unwrap(), "[ 20, 20 ]");
}
