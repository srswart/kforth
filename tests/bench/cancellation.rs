//! Generate real command bodies with counting disabled for the subprocess cleanup control.
use super::*;
use std::{env, fs, path::PathBuf};

#[test]
#[ignore = "invoked by tests/bench/cancellation.py"]
fn write_poll_only_commands() {
    let dir = PathBuf::from(env::var_os("KF_CANCEL_TEST_DIR").unwrap());
    let source = include_str!("cancellation.kf");
    let module = crate::check(source).unwrap();
    let words = module.erased().compiled_words();
    let rust = emit_package(words, Target::Native, None, CommandSteps::Unlimited).unwrap();
    assert!(!rust.source.contains("tasks::tick()?"));
    // Only remove the back-edge poll inside the spinning word for the negative control.
    let spin = words.iter().position(|w| w.path == "spin").unwrap();
    let (prefix, tail) = rust.source.split_once(&format!("fn word_{spin}(")).unwrap();
    let (body, rest) = tail.split_once("\n}").unwrap();
    assert_eq!(body.matches("tasks::poll_cancelled()?;").count(), 1);
    let mutated = body.replace("tasks::poll_cancelled()?;", "");
    fs::write(
        dir.join("mutant.rs"),
        format!("{prefix}fn word_{spin}({mutated}\n}}{rest}"),
    )
    .unwrap();
    fs::write(dir.join("good.rs"), rust.source).unwrap();

    let level = if env::var("KF_TEST_OPT").as_deref() == Ok("1") {
        crate::optimizer::Level::One
    } else {
        crate::optimizer::Level::Zero
    };
    for machine in [
        NativeMachine::MacArm64,
        NativeMachine::LinuxArm64,
        NativeMachine::LinuxX86_64,
    ] {
        let asm = arm64_macos::emit_native_optimized(
            &module,
            Contracts::Off,
            machine,
            CommandSteps::Unlimited,
            level,
        )
        .unwrap();
        assert!(!asm.contains("kf_tick_v1"));
        let call = match machine {
            NativeMachine::MacArm64 => " bl _kf_poll_cancelled_v1\n",
            NativeMachine::LinuxArm64 => " bl kf_poll_cancelled_v1\n",
            NativeMachine::LinuxX86_64 => " call kf_poll_cancelled_v1\n",
        };
        let label = format!("Lword{spin}:\n");
        let (prefix, body) = asm.split_once(&label).unwrap();
        let (before_return, rest) = body.split_once(&format!("Lreturn{spin}:")).unwrap();
        assert_eq!(before_return.matches(call).count(), 1);
        let replacement = if machine == NativeMachine::LinuxX86_64 {
            " xor eax,eax\n"
        } else {
            " mov w0,#0\n"
        };
        let mutated = before_return.replace(call, replacement);
        let stem = machine.name();
        fs::write(
            dir.join(format!("{stem}-mutant.s")),
            format!("{prefix}{label}{mutated}Lreturn{spin}:{rest}"),
        )
        .unwrap();
        fs::write(dir.join(format!("{stem}-good.s")), asm).unwrap();
    }
    fs::write(
        dir.join("runtime.a"),
        include_bytes!(concat!(env!("OUT_DIR"), "/libkf_resource_v2.a")),
    )
    .unwrap();
}

#[test]
fn poll_only_emission_keeps_direct_and_indirect_call_sites() {
    let source = ": add ( i32 -- i32 ) 1+ ; : work ( i32 -- i32 ) add ' add execute ; : main ( -- i32 ) 0 ' work spawn join ;";
    let module = crate::check(source).unwrap();
    let words = module.erased().compiled_words();
    let rust = emit_package(words, Target::Native, None, CommandSteps::Unlimited).unwrap();
    assert_eq!(rust.source.matches("tasks::poll_cancelled()?;").count(), 3);
    for machine in [
        NativeMachine::MacArm64,
        NativeMachine::LinuxArm64,
        NativeMachine::LinuxX86_64,
    ] {
        for level in [crate::optimizer::Level::Zero, crate::optimizer::Level::One] {
            let asm = arm64_macos::emit_native_optimized(
                &module,
                Contracts::Off,
                machine,
                CommandSteps::Unlimited,
                level,
            )
            .unwrap();
            assert_eq!(asm.matches("kf_poll_cancelled_v1").count(), 3);
        }
    }
}
