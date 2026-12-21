//! Emit canonical wasm32 exports for the supported flat input and single result shapes.
use super::{Type, Word, arguments};
use std::fmt::Write;

pub(super) fn owned(word: &Word<'_>) -> bool {
    word.exported
        && word
            .inputs
            .iter()
            .chain(&word.output)
            .any(|v| matches!(v.ty, Type::Buffer | Type::String))
}

pub(super) fn flat_arity(word: &Word<'_>) -> usize {
    word.inputs
        .iter()
        .map(|v| if v.ty == Type::I32 { 1 } else { 2 })
        .sum()
}

/// Both core emitters must expose the same helper names and flat signatures.
pub(super) fn validate_exports(words: &[Word<'_>]) -> Result<(), String> {
    let mut names = std::collections::HashSet::from([String::from("cabi_realloc")]);
    for word in words.iter().filter(|w| owned(w)) {
        if flat_arity(word) > 16 {
            return Err(format!(
                "owned export `{}` exceeds 16 flat Wasm parameters",
                word.name
            ));
        }
        if word
            .output
            .is_some_and(|v| matches!(v.ty, Type::String | Type::Buffer))
        {
            names.insert(format!("cabi_post_{}", word.name));
        }
    }
    for w in words.iter().filter(|w| w.exported) {
        if names.contains(w.name) {
            return Err(format!("canonical ABI export name collision: {}", w.name));
        }
    }
    Ok(())
}

pub(super) fn runtime(out: &mut String) {
    out.push_str("mod exchange {\n");
    out.push_str(include_str!("exchange.rs"));
    out.push_str("}\n");
}

pub(super) fn emit(
    out: &mut String,
    id: usize,
    word: &Word<'_>,
    output: bool,
) -> Result<(), String> {
    let mut params = Vec::new();
    for v in &word.inputs {
        let n = v.id;
        if v.ty == Type::I32 {
            params.push(format!("v{n}: i32"));
        } else {
            params.extend([format!("ptr{n}: usize"), format!("len{n}: usize")]);
        }
    }
    let result = word.output.map(|v| v.ty);
    let abi_result = match result {
        None => "()",
        Some(Type::I32) => "i32",
        _ => "usize",
    };
    writeln!(out, "#[unsafe(export_name = {:?})]", word.name).unwrap();
    writeln!(
        out,
        "pub extern \"C\" fn export_{id}({}) -> {abi_result} {{",
        params.join(", ")
    )
    .unwrap();
    out.push_str("    exchange::checked(exchange::ready());\n");
    if output {
        out.push_str("    start_output();\n");
    }
    out.push_str("    tasks::begin(); clear_failure();\n");
    out.push_str("    let result = exchange::call(|state, inputs| {\n");
    for v in &word.inputs {
        let n = v.id;
        match v.ty {
            Type::Buffer => writeln!(
                out,
                "        let v{n} = inputs.buffer(state, ptr{n}, len{n})?;"
            )
            .unwrap(),
            Type::String => {
                writeln!(out, "        let v{n} = inputs.string(ptr{n}, len{n})?;").unwrap()
            }
            _ => {}
        }
    }
    let args = arguments(&word.inputs, word.needs_depth.then(|| "0".into()));
    writeln!(out, "        let value = word_{id}(state, {args})?;").unwrap();
    out.push_str("        state.check_retained(std::iter::empty())?;\n");
    match result {
        Some(Type::Buffer) => {
            writeln!(out, "        exchange::return_buffer({id}, state, value)").unwrap()
        }
        Some(Type::String) => {
            writeln!(out, "        exchange::return_string({id}, value)").unwrap()
        }
        _ => out.push_str("        Ok(value)\n"),
    }
    out.push_str("    });\n");
    if output {
        out.push_str("    finish_output();\n");
    }
    out.push_str("    result\n}\n");
    if matches!(result, Some(Type::Buffer | Type::String)) {
        let name = format!("cabi_post_{}", word.name);
        writeln!(out, "#[unsafe(export_name = {name:?})]\npub extern \"C\" fn post_{id}(ptr: usize) {{ exchange::post({id}, ptr); }}").unwrap();
    }
    Ok(())
}
