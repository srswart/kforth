use kforth::{
    libraries::assemble_project,
    packages::project,
    tooling::{Encoding, Location, Position, Workspace},
};
use std::path::Path;

const LOAN: &str = include_str!("fixtures/loan-error.kf");
const ROOT: &str = "src/main.kf";
const LIB: &str = "shared/main.kf";

fn pos(line: usize, character: usize) -> Position {
    Position { line, character }
}

#[test]
fn positions_round_trip_only_on_text_boundaries() {
    let text = "é🦀\r\nz\rX\n";
    for (encoding, end) in [
        (Encoding::Utf8, 6),
        (Encoding::Utf16, 3),
        (Encoding::Utf32, 2),
    ] {
        for byte in 0..=text.len() {
            let position = encoding.position(text, byte);
            if !text.is_char_boundary(byte) || byte == 7 {
                assert_eq!(position, None);
            } else {
                assert_eq!(encoding.offset(text, position.unwrap()), Some(byte));
            }
        }
        assert_eq!(encoding.position(text, 6), Some(pos(0, end)));
        assert_eq!(encoding.offset(text, pos(0, end + 1)), None);
        assert_eq!(encoding.offset(text, pos(2, 0)), Some(10));
        assert_eq!(encoding.offset(text, pos(3, 0)), Some(text.len()));
        assert_eq!(encoding.offset(text, pos(4, 0)), None);
        assert_eq!(encoding.position(text, usize::MAX), None);
    }
    assert_eq!(Encoding::Utf16.offset(text, pos(0, 2)), None);
    assert_eq!(Encoding::Utf8.offset(text, pos(0, 3)), None);
    assert_eq!(Encoding::Utf16.position("", 0), Some(pos(0, 0)));
}

fn token(text: &str, location: &Location) -> String {
    let range = &location.range;
    let start = Encoding::Utf16.offset(text, range.start).unwrap();
    let end = Encoding::Utf16.offset(text, range.end).unwrap();
    assert_eq!(start..end, location.span);
    text[location.span.clone()].to_owned()
}

#[test]
fn both_loan_sites_follow_open_root_and_library_bytes() {
    let edit = LOAN.replace('é', "🦀").replace('\n', "\r\n");
    for (file, text, skip) in [
        (ROOT, edit.clone(), 0),
        (LIB, format!("module: A\r\n{edit};module"), 1),
    ] {
        let mut ws = Workspace::new(Encoding::Utf16);
        ws.set_disk(ROOT, "");
        ws.set_disk(LIB, "module: A ;module");
        ws.set_disk("other.kf", "module: Z use: A ;module");
        ws.set_root(ROOT, &["other.kf", LIB]);
        assert!(ws.edit(file, 7, &text));
        let result = ws.accept(ws.snapshot().check()).unwrap();
        let [error] = result.diagnostics.as_slice() else {
            panic!("{result:?}")
        };
        let loan = error.borrow.as_ref().unwrap();
        assert_eq!(token(&text, &error.primary), "drop");
        assert_eq!(token(&text, loan), "&");
        assert_eq!(error.primary.range, pos(3 + skip, 4)..pos(3 + skip, 8));
        assert_eq!(loan.range, pos(1 + skip, 16)..pos(1 + skip, 17));
        for site in [&error.primary, loan] {
            assert_eq!(site.file, file);
            assert_eq!(site.version, Some(7));
        }
    }
}

#[test]
fn generated_word_and_failing_instruction_can_be_in_different_files() {
    let mut ws = Workspace::new(Encoding::Utf16);
    let recipe = "module: Math pub : boom ( -- i32 ) 1 0 / ; ;module";
    let caller = "use: Math\n[ boom ] constant answer";
    ws.set_disk(LIB, recipe);
    ws.set_root(ROOT, &[LIB]);
    ws.edit(ROOT, 1, caller);
    let checked = ws.accept(ws.snapshot().check()).unwrap();
    let error = &checked.diagnostics[0];
    assert!(error.message.contains("division by zero"));
    assert_eq!(error.primary.file, LIB);
    assert_eq!(error.primary.version, None);
    assert_eq!(token(recipe, &error.primary), "/");
    let site = error.expansion.as_ref().unwrap();
    assert_eq!(site.file, ROOT);
    assert_eq!(site.version, Some(1));
    assert_eq!(token(caller, site), "answer");
}

#[test]
fn only_current_dependency_results_reach_both_callers() {
    let library = "module: A pub : n ( -- i32 ) 7 ; ;module";
    let caller = "use: A : main ( -- i32 ) n ;";
    let mut ws = Workspace::new(Encoding::Utf16);
    ws.set_disk(LIB, library);
    for file in [ROOT, "b.kf"] {
        ws.set_disk(file, caller);
        ws.set_root(file, &[LIB]);
    }
    let clean = ws.snapshot();
    assert!(ws.accept(clean.check()).unwrap().diagnostics.is_empty());
    ws.edit(LIB, 2, "module: A use: Missing ;module");
    let old = ws.snapshot();
    let edit = library.replace("pub ", "");
    ws.edit(LIB, 3, &edit);
    let current = ws.snapshot();
    assert!(!ws.edit(LIB, 2, library));
    assert_eq!(old.text(LIB), Some("module: A use: Missing ;module"));
    assert_eq!(clean.text(LIB), Some(library));
    let result = ws.accept(current.check()).unwrap();
    assert_eq!(result.revision, current.revision());
    assert_eq!(result.diagnostics.len(), 2);
    let fresh = assemble_project(caller, &[&edit]).unwrap();
    let expected = kforth::check(&fresh.source).unwrap_err();
    for (error, root) in result.diagnostics.iter().zip(["b.kf", ROOT]) {
        assert_eq!(error.root, root);
        assert_eq!(error.primary.file, root);
        assert_eq!(error.primary.span, fresh.locate(&expected.span).span);
        assert_eq!(error.message, expected.message);
        assert_eq!(token(caller, &error.primary), "n");
    }
    assert!(ws.accept(old.check()).is_none());
    ws.close(LIB);
    assert_eq!(ws.snapshot().text(LIB), Some(library));
    assert!(
        ws.accept(ws.snapshot().check())
            .unwrap()
            .diagnostics
            .is_empty()
    );
    assert!(ws.accept(current.check()).is_none());
}

#[test]
fn locked_callers_retain_visibility_and_pinned_file_identity() {
    let (_, project) = project::open(Path::new("examples/library")).unwrap();
    let mut ws = Workspace::new(Encoding::Utf16);
    ws.set_disk(ROOT, project.caller());
    ws.set_locked_root(ROOT, project.resolution(), |package, path| {
        format!("{package}/{path}")
    })
    .unwrap();
    assert!(
        ws.accept(ws.snapshot().check())
            .unwrap()
            .diagnostics
            .is_empty()
    );
    let call = Encoding::Utf16
        .position(
            project.caller(),
            project.caller().find("Double::scale").unwrap(),
        )
        .unwrap();
    let targets = ws.snapshot().definitions(ROOT, call);
    assert_eq!(targets.len(), 1);
    assert!(targets[0].file.ends_with("/double.kf"));
    let hidden = "use: Base";
    ws.edit(ROOT, 1, hidden);
    let checked = ws.accept(ws.snapshot().check()).unwrap();
    let error = &checked.diagnostics[0];
    assert!(error.message.contains("direct packages"));
    assert_eq!(token(hidden, &error.primary), "Base");
    ws.close(ROOT);
    let base = "scale-base/base.kf";
    let saved = ws.snapshot();
    let text = saved.text(base).unwrap();
    for (version, edit, changed) in [
        (1, text.replace('*', "+"), "+"),
        (2, text.replace('B', "🦀"), "🦀"),
        (3, text.replace('\n', "\r\n"), "\r\n"),
        (4, text.trim_end().to_owned(), ""),
    ] {
        ws.edit(base, version, &edit);
        let checked = ws.accept(ws.snapshot().check()).unwrap();
        let error = &checked.diagnostics[0];
        assert_eq!(error.primary.file, base);
        assert!(ws.snapshot().definitions(ROOT, call).is_empty());
        assert!(error.message.contains("locked"));
        assert_eq!(error.primary.version, Some(version));
        assert_eq!(token(&edit, &error.primary), changed);
        if changed.is_empty() {
            assert_eq!(error.primary.span.start, edit.len());
        }
    }
    ws.close(base);
    assert!(
        ws.accept(ws.snapshot().check())
            .unwrap()
            .diagnostics
            .is_empty()
    );
}

#[test]
fn invalid_headers_and_eof_keep_their_own_file_and_version() {
    let mut ws = Workspace::new(Encoding::Utf16);
    ws.set_root(ROOT, &[LIB]);
    ws.edit(ROOT, 1, ": main ( -- i32 ) 1 0 / ;");
    let missing = ws.accept(ws.snapshot().check()).unwrap();
    assert_eq!(missing.diagnostics[0].primary.file, LIB);
    let incomplete = "module: A\r\n";
    ws.edit(LIB, 1, incomplete);
    let result = ws.accept(ws.snapshot().check()).unwrap();
    let site = &result.diagnostics[0].primary;
    assert_eq!(site.file, LIB);
    assert_eq!(site.range, pos(1, 0)..pos(1, 0));
    assert_eq!(site.version, Some(1));
    assert_eq!(token(incomplete, site), "");
    let broken = "module: A use: Missing ;module";
    ws.edit(LIB, 2, broken);
    ws.set_disk(LIB, "module: A ;module");
    let checked = ws.accept(ws.snapshot().check()).unwrap();
    let error = &checked.diagnostics[0];
    assert_eq!(error.primary.file, LIB);
    assert_eq!(error.primary.version, Some(2));
    assert_eq!(token(broken, &error.primary), "Missing");
    ws.close(LIB);
    // The runtime division would trap if checking invoked main.
    assert!(
        ws.accept(ws.snapshot().check())
            .unwrap()
            .diagnostics
            .is_empty()
    );
}

#[test]
fn a_matching_revision_number_cannot_authorize_another_workspaces_report() {
    let create = |text| {
        let mut ws = Workspace::new(Encoding::Utf8);
        ws.set_root(ROOT, &[]);
        ws.edit(ROOT, 1, text);
        ws
    };
    let mut ws = create(LOAN);
    let other = create("");
    assert_eq!(ws.snapshot().revision(), other.snapshot().revision());
    assert!(ws.accept(other.snapshot().check()).is_none());
    let pending = ws.snapshot().check();
    ws.close(ROOT);
    ws.edit(ROOT, 1, "");
    assert!(ws.accept(pending).is_none());
    let before = ws.snapshot();
    ws.remove_root(ROOT);
    assert!(ws.accept(before.check()).is_none());
}

#[test]
fn registering_a_locked_root_is_atomic_when_two_files_get_the_same_identity() {
    let (_, project) = project::open(Path::new("examples/library")).unwrap();
    let mut ws = Workspace::new(Encoding::Utf16);
    ws.edit(ROOT, 1, LOAN);
    ws.set_root(ROOT, &[]);
    let before = ws.snapshot().check();
    assert!(
        ws.set_locked_root(ROOT, project.resolution(), |_, _| LIB.into())
            .is_err()
    );
    assert_eq!(ws.snapshot().text(LIB), None);
    assert!(ws.accept(before).unwrap().diagnostics[0].borrow.is_some());
}

#[test]
fn diagnostics_use_the_chosen_position_units() {
    for (encoding, column) in [
        (Encoding::Utf8, 18),
        (Encoding::Utf16, 16),
        (Encoding::Utf32, 15),
    ] {
        let mut ws = Workspace::new(encoding);
        ws.set_root(ROOT, &[]);
        ws.edit(ROOT, 1, &LOAN.replace('é', "🦀"));
        let checked = ws.accept(ws.snapshot().check()).unwrap();
        let site = checked.diagnostics[0].borrow.as_ref().unwrap();
        assert_eq!(site.range.start, pos(1, column));
        assert_eq!(site.span, 36..37);
    }
}
