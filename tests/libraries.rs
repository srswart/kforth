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
