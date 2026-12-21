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
    let mut assembly = String::from(".text\n.p2align 2\n");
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
        writeln!(
            assembly,
            ".globl _scorer_{name}\n_scorer_{name}: b Lword{id}"
        )
        .unwrap();
        roots.push(id);
    }
    emit_reachable(&mut assembly, words, roots, None, true).unwrap();
    let dir = exe.parent().unwrap();
    fs::write(dir.join("scorer.s"), assembly).unwrap();
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let runtime = repo.join("src/backend/arm64_macos");
    let status = Command::new("/usr/bin/xcrun")
        .current_dir(dir)
        .args([
            "--sdk",
            "macosx",
            "clang",
            "-arch",
            "arm64",
            "-mmacosx-version-min=13.0",
            "-std=c11",
            "-I",
        ])
        .arg(&runtime)
        .arg("scorer.s")
        .arg(runtime.join("context.c"))
        .arg(repo.join("tests/arm64_macos/scorer.c"))
        .arg(concat!(env!("OUT_DIR"), "/libkf_resource_v1.a"))
        .arg("-Wl,-dead_strip")
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap();
    assert!(status.success());
}
