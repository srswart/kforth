use super::*;
use crate::repl::Session;

fn validate(words: &[Binding], wrappers: &[Operation]) -> Result<(), &'static str> {
    for (i, b) in words.iter().enumerate() {
        if matches!(b.output, Some(Type::Shared(_) | Type::Exclusive(_))) {
            return Err("escaping loan");
        }
        if !wrappers.contains(&b.op) {
            return Err("missing wrapper");
        }
        if b != &Binding::new(b.name, b.op, b.help) || b.help.is_empty() {
            return Err("unsupported contract");
        }
        if words[..i]
            .iter()
            .any(|w| w.name.eq_ignore_ascii_case(b.name) || w.op == b.op)
            || crate::checker::BUILTINS
                .iter()
                .any(|w| w.0.eq_ignore_ascii_case(b.name))
        {
            return Err("ambiguous");
        }
    }
    Ok(())
}

#[test]
fn closed_registry_checks_both_effects_and_coverage() {
    use ImageOp::*;
    let wrappers = [Sample, Grayscale, Invert, Width, Height, Red]
        .map(Operation::Image)
        .into_iter()
        .chain([Operation::Crc32])
        .collect::<Vec<_>>();
    let words: Vec<_> = all().copied().collect();
    assert_eq!(validate(&words, &wrappers), Ok(()));
    assert_eq!(words.len(), wrappers.len());
    assert_eq!(validate(&words, &wrappers[1..]), Err("missing wrapper"));
    let mut wrong = IMAGES[0];
    wrong.output = Some(READ);
    assert_eq!(validate(&[wrong], &wrappers), Err("escaping loan"));
    wrong = IMAGES[5];
    wrong.failure = None;
    assert_eq!(validate(&[wrong], &wrappers), Err("unsupported contract"));
    wrong = IMAGES[1];
    wrong.name = "SAMPLE";
    assert_eq!(validate(&[IMAGES[0], wrong], &wrappers), Err("ambiguous"));
    wrong.name = "DuP";
    assert_eq!(validate(&[wrong], &wrappers), Err("ambiguous"));
}

#[test]
fn registration_drives_help_and_checking() {
    let mut session = Session::default();
    for b in all() {
        let row = session.words().find(|w| w.name == b.name).unwrap();
        assert!(row.effect.ends_with(&b.effect()));
        assert_eq!(row.detail, b.help);
        assert!(crate::check(&format!(": {} ( -- ) ;", b.name)).is_err());
    }
    let line = "sample grayscale &mut invert & width swap & height swap & 0 0 red 0 invert";
    assert_eq!(
        session.feed(line).unwrap().unwrap(),
        "[ 256, 256, Image(256×256, RGBA8), 178, -1 ]"
    );
    for bad in [
        "sample & swap grayscale",
        "define: bad ( -- ) param drop std::fs::read ;",
        "define: t ( -- i32 ) param ; [ sample & width nip ] make t bad",
        ": bad ( -- ) register ;",
    ] {
        assert!(session.feed(bad).is_err(), "{bad}");
    }
}
