//! Lower the reachable, checked integer dictionary to Darwin AArch64 assembly.
use super::Contracts;
use crate::checker::{CheckedModule, Op, Word};
use std::fmt::Write;

pub fn emit_arm64_macos(
    module: &CheckedModule<'_>,
    contracts: Contracts,
) -> Result<String, String> {
    let words = contracts.select(module).linked_words();
    let main = words
        .iter()
        .position(|w| w.path.eq_ignore_ascii_case("main"))
        .ok_or("arm64-macos-direct requires a private main ( -- i32 )")?;
    let mut assembly = String::from(".text\n.p2align 2\n.globl _kf_entry_v1\n");
    let mut pending = vec![main];
    let mut emitted = vec![false; words.len()];
    while let Some(id) = pending.pop() {
        if std::mem::replace(&mut emitted[id], true) {
            continue;
        }
        if id == main {
            assembly.push_str("_kf_entry_v1:\n");
        }
        let word = &words[id];
        emit_word(&mut assembly, id, word)?;
        pending.extend(word.instructions.iter().filter_map(|i| match i.op {
            Op::Call(target) => Some(target),
            _ => None,
        }));
    }
    Ok(assembly)
}

fn emit_word(out: &mut String, id: usize, word: &Word<'_>) -> Result<(), String> {
    writeln!(out, "Lword{id}:").unwrap();
    for inst in &word.instructions {
        match inst.op {
            Op::Integer(n) => {
                let bits = n as u32;
                writeln!(
                    out,
                    " movz w9, #{}\n movk w9, #{}, lsl #16",
                    bits & 65535,
                    bits >> 16
                )
                .unwrap();
            }
            op => {
                return Err(format!(
                    "arm64-macos-direct: {} at bytes {}..{}: unsupported {op:?}",
                    word.path, inst.span.start, inst.span.end
                ));
            }
        }
    }
    out.push_str(" str w9, [x2]\n mov w0, #0\n ret\n");
    Ok(())
}
