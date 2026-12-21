//! Emit test-only entry tables for the existing host calls and their checked word witnesses.
use super::*;
use crate::syntax::Type;
use std::{env, fs, path::PathBuf};

#[test]
#[ignore = "run tests/arm64_macos/parity.py on Apple Silicon"]
fn write_portable_test_dictionaries() {
    let dir = PathBuf::from(env::var_os("KF_PARITY_DIR").unwrap());
    let plan: Vec<(String, Vec<String>, Vec<String>, bool)> =
        serde_json::from_slice(&fs::read(dir.join("cases.json")).unwrap()).unwrap();
    let vocabulary: Vec<_> = crate::checker::BUILTINS
        .iter()
        .filter(|b| !matches!(b.3, Op::Ui(_) | Op::Parameter(_) | Op::Splice(_)))
        .map(|b| b.0)
        .chain(crate::bindings::all().map(|b| b.name))
        .collect();
    fs::write(
        dir.join("words.json"),
        serde_json::to_vec(&vocabulary).unwrap(),
    )
    .unwrap();
    for (case, (path, libraries, names, contracts)) in plan.iter().enumerate() {
        let source = fs::read_to_string(path).unwrap();
        let libs: Vec<_> = libraries
            .iter()
            .map(|p| fs::read_to_string(p).unwrap())
            .collect();
        let text = crate::libraries::assemble(
            &source,
            &libs.iter().map(String::as_str).collect::<Vec<_>>(),
        )
        .unwrap();
        let module = crate::check(&text).unwrap();
        let mode = if *contracts {
            Contracts::Trap
        } else {
            Contracts::Off
        };
        let words = mode.select(&module).linked_words();
        let mut roots = Vec::new();
        let mut assembly = String::from(".text\n.p2align 2\n");
        let mut table =
            String::from(".section __DATA_CONST,__const\n.p2align 3\n.globl _entries\n_entries:\n");
        for name in names {
            let id = words
                .iter()
                .position(|w| w.exported && w.path.eq_ignore_ascii_case(name))
                .unwrap();
            let w = &words[id];
            assert!(w.inputs.iter().chain(&w.output).all(|v| v.ty == Type::I32));
            writeln!(
                table,
                " .quad Lword{id}, {}, {}",
                w.inputs.len(),
                w.output.is_some() as usize
            )
            .unwrap();
            roots.push(id);
        }
        emit_reachable(&mut assembly, words, roots, None, command_meter(words)).unwrap();
        writeln!(
            table,
            ".section __TEXT,__const\n.p2align 3\n.globl _entry_count\n_entry_count: .quad {}",
            names.len()
        )
        .unwrap();
        assembly.push_str(&table);
        writeln!(assembly,".globl _hits\n.zerofill __DATA,__bss,_hits,{},0\n.section __TEXT,__const\n.p2align 3\n.globl _hit_count\n_hit_count: .quad {}",vocabulary.len(),vocabulary.len()).unwrap();
        fs::write(
            dir.join(format!("{case}-trace.s")),
            instrument(&assembly, words, &text, &vocabulary),
        )
        .unwrap();
        fs::write(dir.join(format!("{case}.s")), assembly).unwrap();
    }
    fs::copy(
        concat!(env!("OUT_DIR"), "/libkf_resource_v1.a"),
        dir.join("runtime.a"),
    )
    .unwrap();
}

// Collect runtime witnesses without adding a single instruction to the shipping emitter.
fn instrument(assembly: &str, words: &[Word<'_>], source: &str, vocabulary: &[&str]) -> String {
    use std::collections::HashMap;
    let mut sites = HashMap::new();
    for (id, word) in words.iter().enumerate() {
        for (pc, inst) in word.instructions.iter().enumerate() {
            let spelling = match inst.op {
                Op::Binding(b) => Some(b.name),
                _ => crate::checker::BUILTINS.iter().find_map(|b| {
                    (inst.op == b.3
                        && source
                            .get(inst.span.clone())
                            .is_some_and(|s| s.eq_ignore_ascii_case(b.0)))
                    .then_some(b.0)
                }),
            };
            if let Some(index) = spelling.and_then(|s| vocabulary.iter().position(|&v| v == s)) {
                sites.insert(format!("L{id}_{pc}:"), index);
            }
        }
    }
    let mut traced = String::new();
    for line in assembly.lines() {
        writeln!(traced, "{line}").unwrap();
        if let Some(index) = sites.get(line) {
            // Volatile scratch registers are dead at a checked instruction boundary.
            writeln!(traced," adrp x14, _hits@PAGE\n add x14, x14, _hits@PAGEOFF\n add x14, x14, #{index}\n mov w15, #1\n stlrb w15, [x14]").unwrap();
        }
    }
    traced
}
