//! Test-only owned boundary. Resolve checked export signatures before passing any handle.
use super::*;
use crate::{packages::project, syntax::Type};
use std::{env, fs, path::PathBuf, process::Command};

#[test]
#[ignore = "run tests/arm64_macos/scorer.py with a locked downstream checkout"]
fn build_checked_scorer() {
    let project_path = PathBuf::from(env::var_os("KF_SCORER_PROJECT").unwrap());
    let exe = PathBuf::from(env::var_os("KF_SCORER_OUTPUT").unwrap());
    let (_, project) = project::open(&project_path).unwrap();
    let source = project.assemble().unwrap();
    let solutions =
        crate::synth::Solutions::load(&source, &project_path.join(crate::synth::FILE)).unwrap();
    let checked = solutions.verify(&source).unwrap();
    let words = checked.erased().linked_words();
    let mut assembly = Assembly::new(NativeMachine::test_host());
    let mut roots = Vec::new();
    for (name, inputs, output) in [
        ("handle", &[Type::Buffer][..], Type::Buffer),
        ("status", &[][..], Type::I32),
    ] {
        let id = words
            .iter()
            .position(|w| w.exported && w.path.eq_ignore_ascii_case(name))
            .expect("missing scorer export");
        let word = &words[id];
        assert!(
            word.inputs.iter().map(|v| v.ty).eq(inputs.iter().copied()),
            "{name} inputs"
        );
        assert_eq!(word.output.map(|v| v.ty), Some(output), "{name} output");
        assembly.global(&format!("scorer_{name}"));
        assembly.jump(&format!("Lword{id}"));
        roots.push(id);
    }
    emit_reachable(&mut assembly, words, roots, None, TaskChecks::Counted).unwrap();
    let dir = exe.parent().unwrap();
    fs::write(dir.join("scorer.s"), assembly.finish()).unwrap();
    fs::write(
        dir.join("runtime.a"),
        include_bytes!(concat!(env!("OUT_DIR"), "/libkf_resource_v2.a")),
    )
    .unwrap();
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let runtime = repo.join("src/backend/arm64_macos");
    let mut cc = if cfg!(target_os = "macos") {
        let mut c = Command::new("/usr/bin/xcrun");
        c.args([
            "--sdk",
            "macosx",
            "clang",
            "-arch",
            "arm64",
            "-mmacosx-version-min=13.0",
        ]);
        c
    } else {
        Command::new("/usr/bin/cc")
    };
    let status = cc
        .current_dir(dir)
        .args(["-std=c11", "-I"])
        .arg(&runtime)
        .arg("scorer.s")
        .arg(runtime.join("context.c"))
        .arg(repo.join("tests/arm64_macos/scorer.c"))
        .arg("runtime.a")
        .args(if cfg!(target_os = "macos") {
            &["-Wl,-dead_strip"][..]
        } else {
            &["-pthread", "-ldl", "-lm"]
        })
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap();
    assert!(status.success());
}
