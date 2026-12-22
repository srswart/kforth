//! Subprocess entry for the publication gate. Tool and archive substitution exist only in tests.
use super::*;
use crate::driver::build::native_publication::ARCHIVE;
use kforth::backend::{Contracts, NativeMachine, emit_native};
use std::{env, fs};

fn fixture_assembly(module: &kforth::checker::CheckedModule<'_>) -> String {
    let level = match env::var("KF_TEST_OPT").as_deref() {
        Ok("1") => kforth::optimizer::Level::One,
        Ok("0") | Err(_) => kforth::optimizer::Level::Zero,
        _ => panic!("invalid fixture level"),
    };
    kforth::backend::emit_native_optimized(
        module,
        Contracts::Off,
        machine(),
        kforth::backend::CommandSteps::Unlimited,
        level,
    )
    .unwrap()
}

fn machine() -> NativeMachine {
    if cfg!(target_os = "macos") {
        NativeMachine::MacArm64
    } else if cfg!(target_arch = "aarch64") {
        NativeMachine::LinuxArm64
    } else {
        NativeMachine::LinuxX86_64
    }
}
fn tool() -> &'static Path {
    Path::new(if cfg!(target_os = "macos") {
        "/usr/bin/xcrun"
    } else {
        "/usr/bin/cc"
    })
}

#[test]
#[ignore = "invoked by tests/arm64_macos/publication.py"]
fn link_fixture() {
    let root = PathBuf::from(env::var_os("KF_LINK_TEST_DIR").unwrap());
    let text = fs::read_to_string(root.join("main.kf")).unwrap();
    let assembly = fixture_assembly(&kforth::check(&text).unwrap());
    let mut archive = env::var_os("KF_TEST_ARCHIVE")
        .map(|p| fs::read(p).unwrap())
        .unwrap_or_else(|| ARCHIVE.to_vec());
    if env::var_os("KF_TEST_OLD_ABI").is_some() {
        // Same length, same architecture and all the actual resource functions.
        // Only the advertised ABI symbol differs in the object and archive index.
        let marker = if cfg!(target_os = "macos") {
            b"kf_arm64_runtime_abi_v2"
        } else {
            b"kf_linux_runtime_abi_v2"
        };
        let mut matches = 0;
        while let Some(at) = archive.windows(marker.len()).position(|s| s == marker) {
            archive[at + marker.len() - 1] = b'1';
            matches += 1;
        }
        assert!(
            matches >= 2,
            "expected an archive index and a symbol definition"
        );
    }
    let tool = env::var_os("KF_TEST_XCRUN").map_or_else(|| tool().to_owned(), PathBuf::from);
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
    let asm = emit_native(&module, Contracts::Off, machine()).unwrap();
    let host = concat!(
        "#define _POSIX_C_SOURCE 200809L\n#define main kf_batch\n",
        include_str!("../../src/backend/arm64_macos/command.c"),
        "\n#undef main\n",
        include_str!("throughput.c")
    );
    link_with(&root.join("arm"), &asm, host, ARCHIVE, tool()).unwrap();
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

#[test]
#[ignore = "run the generated word from the independent C ABI caller"]
fn abi_fixture() {
    let dir = PathBuf::from(env::var_os("KF_ABI_DIR").unwrap());
    let module = kforth::check(
        ": square ( i32 -- i32 ) dup * ; : main ( -- i32 ) 65 emit depth 3 - square ;",
    )
    .unwrap();
    let mut asm = fixture_assembly(&module);
    // Observe the real call site before a C prologue can realign the stack.
    let (call, observer) = match machine() {
        NativeMachine::LinuxX86_64 => ("call kf_emit", "lea rax,[rsp+8]\n and eax,15\n ret"),
        NativeMachine::LinuxArm64 => ("bl kf_emit", "mov x9,sp\n and x0,x9,#15\n ret"),
        NativeMachine::MacArm64 => ("bl _kf_emit", "mov x9,sp\n and x0,x9,#15\n ret"),
    };
    assert_eq!(asm.matches(call).count(), 1);
    asm = asm.replace(call, &call.replace("kf_emit", "kf_test_alignment"));
    let symbol = call
        .split_once(' ')
        .unwrap()
        .1
        .replace("kf_emit", "kf_test_alignment");
    asm.push_str(&format!(".text\n{symbol}:\n {observer}\n"));
    link_with(
        &dir,
        &asm,
        include_str!("../../tests/linux_direct/abi.c"),
        ARCHIVE,
        tool(),
    )
    .unwrap();
}
