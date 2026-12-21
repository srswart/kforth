//! Subprocess entry for the publication gate. Tool and archive substitution exist only in tests.
use super::*;
use kforth::backend::{Contracts, emit_arm64_macos};
use std::env;

#[test]
#[ignore = "invoked by tests/arm64_macos/publication.py"]
fn link_fixture() {
    let root = PathBuf::from(env::var_os("KF_LINK_TEST_DIR").unwrap());
    let text = fs::read_to_string(root.join("main.kf")).unwrap();
    let assembly = emit_arm64_macos(&kforth::check(&text).unwrap(), Contracts::Off).unwrap();
    let mut archive = ARCHIVE.to_vec();
    if env::var_os("KF_TEST_OLD_ABI").is_some() {
        // Same length, same architecture and all the actual resource functions.
        // Only the advertised ABI symbol differs in the object and archive index.
        let marker = b"kf_arm64_runtime_abi_v1";
        let mut matches = 0;
        while let Some(at) = archive.windows(marker.len()).position(|s| s == marker) {
            archive[at + marker.len() - 1] = b'0';
            matches += 1;
        }
        assert!(
            matches >= 2,
            "expected an archive index and a symbol definition"
        );
    }
    let tool =
        env::var_os("KF_TEST_XCRUN").map_or_else(|| PathBuf::from("/usr/bin/xcrun"), PathBuf::from);
    let result = link_with(
        &root.join("published"),
        &assembly,
        include_str!("../../src/backend/arm64_macos/command.c"),
        &archive,
        &tool,
    );
    match result {
        Ok(path) => fs::write(root.join("success"), path.as_os_str().as_encoded_bytes()).unwrap(),
        Err(reason) => panic!("{reason}"),
    }
}

#[test]
#[ignore = "invoked by tests/arm64_macos/performance.py"]
fn time_command_entries() {
    use kforth::backend::{Target, emit_checked};
    let root = PathBuf::from(env::var_os("KF_PERF_WORK").unwrap());
    let source = fs::read_to_string(root.join("batch.kf")).unwrap();
    let module = kforth::check(&source).unwrap();
    let asm = emit_arm64_macos(&module, Contracts::Off).unwrap();
    let host = concat!(
        "#define main kf_batch\n",
        include_str!("../../src/backend/arm64_macos/command.c"),
        "\n#undef main\n",
        include_str!("throughput.c")
    );
    link_with(
        &root.join("arm"),
        &asm,
        host,
        ARCHIVE,
        Path::new("/usr/bin/xcrun"),
    )
    .unwrap();
    let package = emit_checked(&module, Target::Native, Contracts::Off).unwrap();
    assert_eq!(package.source.matches("fn main()").count(), 1);
    let mut native = package.source.replace("fn main()", "fn kf_batch()");
    native.push_str(include_str!("throughput_host.rs.inc"));
    for (name, data) in [
        ("Cargo.toml", package.manifest),
        ("Cargo.lock", package.lockfile),
        ("program.rs", native),
    ] {
        fs::write(root.join(name), data).unwrap();
    }
}
