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
        let mut assembly = Assembly::new(NativeMachine::test_host());
        let mut table = String::new();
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
        emit_reachable(
            &mut assembly,
            words,
            roots,
            None,
            TaskChecks::for_program(command_meter(words), true),
        )
        .unwrap();
        assembly.data(true);
        assembly.push_str(".p2align 3\n");
        assembly.global("entries");
        assembly.push_str(&table);
        assembly.data(false);
        assembly.push_str(".p2align 3\n");
        assembly.global("entry_count");
        writeln!(assembly, " .quad {}", names.len()).unwrap();
        let hits = assembly.symbol("hits");
        writeln!(assembly, " .comm {hits},{},1", vocabulary.len()).unwrap();
        assembly.data(false);
        assembly.push_str(".p2align 3\n");
        assembly.global("hit_count");
        writeln!(assembly, " .quad {}", vocabulary.len()).unwrap();
        let text_asm = assembly.finish();
        fs::write(
            dir.join(format!("{case}-trace.s")),
            instrument(&text_asm, words, &text, &vocabulary),
        )
        .unwrap();
        fs::write(dir.join(format!("{case}.s")), text_asm).unwrap();
    }
    fs::write(
        dir.join("runtime.a"),
        include_bytes!(concat!(env!("OUT_DIR"), "/libkf_resource_v2.a")),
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
                sites.insert(format!("/* checked {id} {pc} */"), index);
            }
        }
    }
    let mut traced = String::new();
    for line in assembly.lines() {
        writeln!(traced, "{line}").unwrap();
        if let Some(index) = sites.get(line) {
            // Volatile scratch registers are dead at a checked instruction boundary.
            let mut witness = Assembly::new(NativeMachine::test_host());
            witness.text.clear();
            if witness.x86() {
                writeln!(witness, " mov BYTE PTR [rip+hits+{index}],1").unwrap();
            } else {
                witness.label_address(14, "", &witness.symbol("hits"));
                writeln!(
                    witness,
                    " add x14, x14, #{index}\n mov w15, #1\n stlrb w15, [x14]"
                )
                .unwrap();
            }
            traced.push_str(&witness.text);
        }
    }
    traced
}
