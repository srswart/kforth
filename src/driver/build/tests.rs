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

#[test]
fn frozen_rebuild_refuses_changed_resolution_and_missing_input() {
    let dir = env::temp_dir().join(format!("kforth-fixture-{}", std::process::id()));
    let dep = dir.join("fixture");
    fs::create_dir_all(dep.join("src")).unwrap();
    let spec = "[package]\nname = \"fixture\"\nversion = \"1.0.0\"\nedition = \"2024\"\n";
    fs::write(dep.join("Cargo.toml"), spec).unwrap();
    fs::write(dep.join("src/lib.rs"), "pub const ANSWER: i32 = 42;").unwrap();
    let mut package = Package {
        manifest: "[workspace]\n[package]\nname = \"program\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[[bin]]\nname = \"program\"\npath = \"program.rs\"\n[dependencies]\nfixture = { path = \"fixture\" }\n".into(),
        source: "fn main() { println!(\"{}\",fixture::ANSWER); }".into(),
        lockfile: "version = 4\n[[package]]\nname = \"fixture\"\nversion = \"1.0.0\"\n[[package]]\nname = \"program\"\nversion = \"0.0.0\"\ndependencies = [\"fixture\"]\n".into(),
    };
    let path = build(&dir, &package, Target::Native).unwrap();
    assert_eq!(Command::new(&path).output().unwrap().stdout, b"42\n");
    // A stale lock lying on disk must not override the compiler's input.
    fs::write(dir.join("Cargo.lock"), "bad lock").unwrap();
    build(&dir, &package, Target::Native).unwrap();
    fs::write(dep.join("Cargo.toml"), spec.replace("1.0.0", "1.1.0")).unwrap();
    let error = build(&dir, &package, Target::Native).unwrap_err();
    assert!(
        error.contains("lock file") || error.contains("lockfile"),
        "{error}"
    );
    package.lockfile = package.lockfile.replace("1.0.0", "1.1.0");
    build(&dir, &package, Target::Native).unwrap();
    fs::remove_file(dep.join("Cargo.toml")).unwrap();
    let error = build(&dir, &package, Target::Native).unwrap_err();
    assert!(
        error.contains("fixture") && error.contains("cargo fetch --locked"),
        "{error}"
    );
    assert!(path.is_file());
    fs::remove_dir_all(dir).unwrap();
}
