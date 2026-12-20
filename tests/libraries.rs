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

#[test]
fn project_sites_keep_the_original_attachment_index_and_file_offsets() {
    use kforth::libraries::assemble_project;
    let bad = BASE.replacen('\n', "\n: broken ( -- ) \"🙂\" drop missing ;\n", 1);
    let project = assemble_project(COMBINED, &[TRIPLE, DOUBLE, &bad]).unwrap();
    assert_eq!(project.modules, ["Triple", "Double", "Base"]);
    let error = check(&project.source).unwrap_err();
    let site = project.locate(&error.span);
    assert_eq!((site.file, site.line, site.column), (3, 2, 26));
    assert_eq!(&bad[site.span], "missing");

    let root = "use: Absent";
    let project = assemble_project(root, &[BASE]).unwrap();
    let error = check(&project.source).unwrap_err();
    let site = project.locate(&error.span);
    assert_eq!((site.file, site.line, site.column), (0, 1, 6));
    assert_eq!(&root[site.span], "Absent");
}

#[test]
fn project_graph_errors_point_to_the_offending_header_token() {
    use kforth::libraries::assemble_project;
    for (files, id, token) in [
        (vec![TRIPLE, DOUBLE], 2, "Base"),
        (vec![BASE, "module: base ;module"], 2, "base"),
        (
            vec!["module: A use: B ;module", "module: B use: A ;module"],
            2,
            "A",
        ),
        (vec!["broken"], 1, "broken"),
    ] {
        let error = assemble_project("", &files).unwrap_err();
        assert_eq!(error.site.file, id);
        assert_eq!(&files[id - 1][error.site.span], token);
        assert_eq!(assemble("", &files).unwrap_err(), error.message);
    }
}

#[test]
fn numeric_helpers_are_scoped_and_leave_local_and_default_words_alone() {
    let numeric = std::fs::read_to_string("stdlib/numeric.kf").unwrap();
    let mut s = Session::default();
    let local = ": clamp ( -- i32 ) 42 ;";
    assert_eq!(s.run(&format!("{local} clamp")).unwrap(), "[ 42 ]");
    s.run_with_libraries(local, &[&numeric]).unwrap();
    assert!(
        s.submit("11 0 10 Numeric::clamp")
            .unwrap_err()
            .contains("use:")
    );
    s.submit("use: numeric use: NUMERIC").unwrap();
    assert_eq!(
        s.submit("clamp 11 0 10 Numeric::clamp 2 spaces space")
            .unwrap(),
        "[ 42, 10 ]"
    );
    assert_eq!(s.take_output(), "   ");
    assert!(
        s.submit("see numeric::clamp")
            .unwrap()
            .contains("ordered-clamp")
    );
    assert!(!s.submit("words").unwrap().contains("ordered-clamp"));
    for line in ["0 1 2 Numeric::ordered-clamp", "' Numeric::ordered-clamp"] {
        assert!(s.submit(line).unwrap_err().contains("private"));
        assert_eq!(s.submit(".s").unwrap(), "[ 42, 10 ]");
    }
    s.submit("reset").unwrap();
    assert!(
        s.submit("use: Numeric")
            .unwrap_err()
            .contains("missing module")
    );
    assert_eq!(
        s.run(include_str!("../examples/format.kf")).unwrap(),
        "[ 7 ]"
    );
    assert_eq!(s.take_output(), "A   B\nAB\n7 \n");
}

#[test]
fn numeric_clamp_and_membership_agree_for_ordered_reversed_and_equal_limits() {
    let numeric = std::fs::read_to_string("stdlib/numeric.kf").unwrap();
    let mut session = Session::default();
    session
        .run_with_libraries("use: Numeric", &[&numeric])
        .unwrap();
    for a in [i32::MIN, -10, 0, 10, i32::MAX] {
        for b in [i32::MIN, -10, 0, 10, i32::MAX] {
            for x in [i32::MIN, -11, -10, -2, 0, 5, 10, 11, i32::MAX] {
                let lo = a.min(b);
                let hi = a.max(b);
                let value = x.clamp(lo, hi);
                let flag = if (lo..=hi).contains(&x) { -1 } else { 0 };
                let call = format!("99 {x} {a} {b} clamp {x} {a} {b} in-range?");
                assert_eq!(
                    session.submit(&call).unwrap(),
                    format!("[ 99, {value}, {flag} ]"),
                    "{call}"
                );
                session.submit("clear").unwrap();
            }
        }
    }
}
