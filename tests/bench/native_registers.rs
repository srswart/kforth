//! Expose checked words to an independent ABI caller. Fast paths are separately selectable here.
use super::*;
use std::{env, fs, path::PathBuf};

#[test]
#[ignore = "invoked by tests/bench/native_registers.py"]
fn write_native_register_controls() {
    let dir = PathBuf::from(env::var_os("KF_REGISTER_DIR").unwrap());
    let checked = crate::check(include_str!("native-registers.kf")).unwrap();
    let words = checked.linked_words();
    for (calls, branches) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut asm = Assembly::new(NativeMachine::test_host());
        asm.scalar_calls = calls;
        asm.fuse_branches = branches;
        let mut roots = vec![];
        for (name, label) in [
            ("pressure", "kf_entry_v1"),
            ("mixed-entries", "mixed"),
            ("signed-route", "signed_route"),
            ("unsigned-route", "unsigned_route"),
            ("shared-flag", "shared_flag"),
        ] {
            let id = words.iter().position(|w| w.name == name).unwrap();
            asm.global(label);
            asm.jump(&format!("Lword{id}"));
            roots.push(id);
        }
        emit_level(
            Level::One,
            &mut asm,
            words,
            roots,
            None,
            TaskChecks::Counted,
        )
        .unwrap();
        let text = asm.finish();
        let id = words
            .iter()
            .position(|w| w.name == "mixed-entries")
            .unwrap();
        let narrow = words.iter().position(|w| w.name == "narrow-sum").unwrap();
        let body = text
            .split_once(&format!("Lword{id}:"))
            .unwrap()
            .1
            .split_once(&format!("Lreturn{id}:"))
            .unwrap()
            .0;
        assert_eq!(body.contains(&format!(" Lscalar{narrow}\n")), calls);
        let id = words.iter().position(|w| w.name == "signed-route").unwrap();
        let body = text
            .split_once(&format!("Lword{id}:"))
            .unwrap()
            .1
            .split_once(&format!("Lreturn{id}:"))
            .unwrap()
            .0;
        assert_eq!(
            body.contains("csetm") || body.contains("setl al"),
            !branches
        );
        let flag = words.iter().position(|w| w.name == "shared-flag").unwrap();
        let body = text
            .split_once(&format!("Lword{flag}:"))
            .unwrap()
            .1
            .split_once(&format!("Lreturn{flag}:"))
            .unwrap()
            .0;
        assert!(body.contains("csetm") || body.contains("setl al"));
        fs::write(
            dir.join(format!("{}{}.s", u8::from(calls), u8::from(branches))),
            text,
        )
        .unwrap();
    }
    fs::write(
        dir.join("runtime.a"),
        include_bytes!(concat!(env!("OUT_DIR"), "/libkf_resource_v2.a")),
    )
    .unwrap();
}
