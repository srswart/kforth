use kforth::tooling::{Encoding, Position, Snapshot, Workspace};

const ROOT: &str = "app.kf";
const DOUBLE: &str = include_str!("../examples/library/double.kf");
const TRIPLE: &str = include_str!("../examples/library/triple.kf");
const BASE: &str = include_str!("../examples/library/base.kf");
const BOTH: &str = include_str!("../examples/library/combined.kf");

fn project(source: &str) -> Workspace {
    let mut ws = Workspace::new(Encoding::Utf16);
    ws.set_disk("a/math.kf", DOUBLE);
    ws.set_disk("b/math.kf", TRIPLE);
    ws.set_disk("base.kf", BASE);
    ws.set_root(ROOT, &["b/math.kf", "a/math.kf", "base.kf"]);
    ws.edit(ROOT, 1, source);
    ws
}

fn at(text: &str, needle: &str) -> Position {
    Encoding::Utf16
        .position(text, text.find(needle).unwrap())
        .unwrap()
}

fn labels(view: &Snapshot, at: Position) -> Vec<String> {
    view.completions(ROOT, at)
        .into_iter()
        .map(|item| item.label)
        .collect()
}

#[test]
fn qualified_calls_keep_their_files_and_follow_unsaved_changes() {
    let mut ws = project(BOTH);
    let first = ws.snapshot();
    for (name, file) in [
        ("Double::scale", "a/math.kf"),
        ("Triple::scale", "b/math.kf"),
    ] {
        let p = at(BOTH, name);
        let hover = first.hover(ROOT, p).unwrap();
        assert!(hover.description.contains(name) && hover.description.contains("i32 -- i32"));
        assert_eq!(&BOTH[hover.location.span], name);
        let defs = first.definitions(ROOT, p);
        assert_eq!(defs.len(), 1);
        assert_eq!(defs[0].file, file);
        assert_eq!(&first.text(file).unwrap()[defs[0].span.clone()], "scale");
        assert_eq!(defs[0].range.start, pos(3, 8));
    }
    let p = at(BOTH, "Double::");
    let choices = labels(&first, p);
    for allowed in ["Double::scale", "Triple::scale", "len"] {
        assert!(choices.iter().any(|s| s == allowed));
    }
    for hidden in [
        "scale",
        "factor",
        "Double::factor",
        "Base::apply",
        "main",
        "combined",
    ] {
        assert!(!choices.iter().any(|s| s == hidden), "{hidden}");
    }
    let private = at(DOUBLE, "factor Base");
    assert!(
        first
            .completions("a/math.kf", private)
            .iter()
            .any(|c| c.label == "factor")
    );
    ws.edit("a/math.kf", 42, &format!("\\ 🦀\r\n{DOUBLE}"));
    let new = ws.snapshot().definitions(ROOT, p);
    assert_eq!(new[0].version, Some(42));
    assert_eq!(new[0].range.start, pos(4, 8));
    assert_eq!(first.definitions(ROOT, p)[0].range.start, pos(3, 8));
}

fn pos(line: usize, character: usize) -> Position {
    Position { line, character }
}

#[test]
fn hover_uses_the_checked_instance_and_borrow_contract() {
    let text = include_str!("../examples/generics.kf");
    let s = project(text).snapshot();
    for (site, expected, ownership) in [
        ("keep\n", "i32 -- i32", "copy"),
        ("keep\n    Label", "Label -- Label", "move"),
        ("len nip", "&String -- i32", "borrow"),
    ] {
        let info = s.hover(ROOT, at(text, site)).unwrap();
        let desc = info.description;
        assert!(
            desc.contains(expected) && desc.to_lowercase().contains(ownership),
            "{desc}"
        );
    }
    assert!(s.definitions(ROOT, at(text, "len nip")).is_empty());
    assert_eq!(
        s.definitions(ROOT, at(text, "keep\n    Label"))[0]
            .range
            .start,
        at(text, "keep (")
    );
    assert_eq!(
        s.definitions(ROOT, at(text, "Label.text"))[0].range.start,
        at(text, "Label (")
    );
}

#[test]
fn an_earlier_call_survives_local_shadowing_and_ambiguity_has_no_target() {
    let text = "use: Double\n: before ( i32 -- i32 ) SCALE ;\n: scale ( i32 -- i32 ) 5 * ;\n: after ( i32 -- i32 ) scale ;";
    let view = project(text).snapshot();
    assert_eq!(
        view.definitions(ROOT, at(text, "SCALE"))[0].file,
        "a/math.kf"
    );
    let target = view.definitions(ROOT, at(text, "scale ;"));
    assert_eq!(target[0].file, ROOT);
    assert_eq!(target[0].range.start, pos(2, 2));
    let ambiguous = "use: Double use: Triple : x ( i32 -- i32 ) scale ;";
    let s = project(ambiguous).snapshot();
    let p = at(ambiguous, "scale");
    assert!(s.definitions(ROOT, p).is_empty());
    let reason = s.hover(ROOT, p).unwrap().description;
    assert!(
        reason.contains("ambiguous")
            && reason.contains("Double::scale")
            && reason.contains("Triple::scale")
    );
    for bad in ["Double::factor", "Base::apply", "future"] {
        let text = format!("use: Double : x ( -- ) {bad} ; : future ( -- ) ;");
        let s = project(&text).snapshot();
        assert!(s.definitions(ROOT, at(&text, bad)).is_empty(), "{bad}");
    }
}

#[test]
fn an_unfinished_caller_offers_only_visible_words_and_declared_signatures() {
    let text =
        "use: Double\ngeneric: keep ( T -- T ) ;\n: unfinished ( i32 -- i32 ) keep Double::sc";
    let ws = project(text);
    let s = ws.snapshot();
    let end = Encoding::Utf16.position(text, text.len()).unwrap();
    assert_eq!(labels(&s, end), ["Double::scale"]);
    let hover = s.hover(ROOT, at(text, "keep Double")).unwrap();
    assert!(
        hover.description.contains("T -- T") && hover.description.contains("declared"),
        "{}",
        hover.description
    );
    assert!(!ws.accept(s.check()).unwrap().diagnostics.is_empty());
    let text = ": sample-word ( -- ) \"len\" drop ( len ) \\ len\n ;";
    let s = project(text).snapshot();
    for (offset, _) in text.match_indices("len") {
        let p = pos(0, offset + 1);
        assert!(s.hover(ROOT, p).is_none());
        assert!(s.completions(ROOT, p).is_empty());
    }
}

#[test]
fn generated_names_return_the_invocation_and_template_and_compiler_words_keep_their_identity() {
    let text = include_str!("fixtures/generated.kf");
    let s = project(text).snapshot();
    let p = at(text, "add-two add-ten");
    let targets = s.definitions(ROOT, p);
    assert_eq!(
        targets
            .iter()
            .map(|t| &text[t.span.clone()])
            .collect::<Vec<_>>(),
        ["add-two", "adder"]
    );
    let hover = s.hover(ROOT, p).unwrap().description;
    assert!(
        hover.contains("generated") && hover.contains("adder") && hover.contains("i32 -- i32"),
        "{hover}"
    );
    let text = include_str!("fixtures/recipe.kf");
    let targets = project(text)
        .snapshot()
        .definitions(ROOT, at(text, "finish! ;"));
    assert_eq!(targets[0].range.start, at(text, "finish! ("));
}

#[test]
fn return_stack_reads_have_no_data_stack_input() {
    let text = ": test ( i32 -- i32 ) >r r@ r> + ;";
    let view = project(text).snapshot();
    for op in ["r@", "r>"] {
        let description = view.hover(ROOT, at(text, op)).unwrap().description;
        assert!(description.contains("( -- i32 )"), "{description}");
    }
}

#[test]
fn a_rejected_dictionary_cannot_redirect_an_existing_call() {
    let text = ": answer ( -- i32 ) 42 ; : main ( -- i32 ) answer ; : ANSWER ( -- i32 ) 0 ;";
    let view = project(text).snapshot();
    let p = at(text, "answer ;");
    assert!(view.definitions(ROOT, p).is_empty());
    assert!(view.hover(ROOT, p).is_none());
    assert!(labels(&view, p).is_empty());
}

#[test]
fn a_shared_source_cannot_choose_between_two_backing_files_by_iteration_order() {
    let mut ws = Workspace::new(Encoding::Utf8);
    let middle = "module: Middle use: Base pub : read ( -- i32 ) value ; ;module";
    ws.set_disk("middle", middle);
    for (root, base) in [("left", "base1"), ("right", "base2")] {
        ws.set_disk(base, "module: Base pub : value ( -- i32 ) 42 ; ;module");
        ws.set_disk(root, "use: Middle : main ( -- i32 ) read ;");
        ws.set_root(root, &["middle", base]);
    }
    let p = at(middle, "value");
    let both = ws.snapshot();
    assert!(ws.accept(both.check()).unwrap().diagnostics.is_empty());
    assert!(both.definitions("middle", p).is_empty());
    ws.remove_root("left");
    assert_eq!(ws.snapshot().definitions("middle", p)[0].file, "base2");
}

#[test]
fn member_completion_replaces_the_full_token_across_position_encodings() {
    let text = "sequence: Ints i32 ;\r\n: demo ( -- Ints ) \"🦀\" drop 1 Ints &mut 4 Ints.push ;";
    let offset = text.find("Ints.push").unwrap();
    for encoding in [Encoding::Utf8, Encoding::Utf16, Encoding::Utf32] {
        let mut ws = Workspace::new(encoding);
        ws.set_disk(ROOT, text);
        ws.set_root(ROOT, &[]);
        let s = ws.snapshot();
        let p = encoding.position(text, offset + "Ints.pu".len()).unwrap();
        let choices = s.completions(ROOT, p);
        assert_eq!(choices.len(), 1);
        assert_eq!(choices[0].label, "Ints.push");
        assert_eq!(
            choices[0].replace,
            encoding.position(text, offset).unwrap()..encoding.position(text, offset + 9).unwrap()
        );
        let hover = s.hover(ROOT, p).unwrap().description;
        assert!(
            hover.contains("&mut Ints i32 --") && hover.contains("exclusive borrow"),
            "{hover}"
        );
        assert_eq!(s.definitions(ROOT, p)[0].range.start, pos(0, 10));
    }
}

#[test]
fn colon_triggers_complete_before_a_member_exists_without_rebinding_the_prefix() {
    for (prefix, tail) in [
        ("Double:", ""),
        ("Double::", ""),
        ("Double::", " ;\n: later ( -- ) ;"),
    ] {
        let text = format!("use: Double\n: x ( i32 -- i32 ) {prefix}{tail}");
        let ws = project(&text);
        let view = ws.snapshot();
        let token = at(&text, prefix);
        let end = pos(token.line, token.character + prefix.len());
        let items = view.completions(ROOT, end);
        assert_eq!(items.len(), 1, "{text}");
        assert_eq!(items[0].label, "Double::scale");
        assert_eq!(items[0].replace, token..end);
        assert!(view.hover(ROOT, token).is_none());
        assert!(view.definitions(ROOT, token).is_empty());
        let report = ws.accept(view.check()).unwrap();
        assert_eq!(&text[report.diagnostics[0].primary.span.clone()], prefix);
        if !tail.is_empty() {
            assert_eq!(
                view.definitions(ROOT, at(&text, "later"))[0].range.start,
                pos(2, 2)
            );
        }
    }
    let inactive = ": x ( i32 -- i32 ) Double::";
    let p = pos(0, inactive.len());
    assert!(labels(&project(inactive).snapshot(), p).is_empty());
}
