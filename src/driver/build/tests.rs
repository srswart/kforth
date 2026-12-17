use super::*;

#[test]
fn only_selects_the_program_artifact_for_the_requested_target() {
    let messages = br#"{"reason":"compiler-artifact","target":{"kind":["bin"],"name":"other"},"executable":"wrong"}
{"reason":"compiler-artifact","target":{"kind":["cdylib"],"name":"program"},"filenames":["unused.d","lib x.wasm"]}
{"reason":"compiler-artifact","target":{"kind":["bin"],"name":"program"},"executable":"a b/program"}
{"reason":"build-finished","success":true}"#;
    assert_eq!(
        artifact(messages, Target::Wasm).unwrap(),
        Path::new("lib x.wasm")
    );
    assert_eq!(
        artifact(messages, Target::Native).unwrap(),
        Path::new("a b/program")
    );
    assert!(artifact(b"", Target::Native).is_err());
    assert!(artifact(b"broken", Target::Wasm).is_err());
}

#[test]
fn missing_standard_library_suggests_the_correct_target() {
    let error = cargo_error(Target::Wasi, "error[E0463]: can't find crate for `std`");
    assert!(error.contains("rustup target add wasm32-wasip1"));
    assert!(error.contains("E0463"));
}
