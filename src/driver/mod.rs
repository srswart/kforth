mod build;
mod terminal;

use build::Backend;
use kforth::{backend::Target, libraries, repl::Session};
use std::{ffi::OsString, fs, path::Path};

const HELP: &str = "Usage:
  kforth --version
  kforth repl [--lib module.kf | --stdlib NAME]...
  kforth check <file.kf> [--lib module.kf | --stdlib NAME]...
  kforth build <file.kf> [--target native|wasm|wasi|wasm-direct] [--lib module.kf | --stdlib NAME]...

Print the resulting path on success. Native, wasm and wasi build through Cargo.
Experimental wasm-direct builds integer programs with branches, loops, modules,
generated words, typed tokens, UTF-8 output, cells, buffers, strings, records and\nconcrete generic words without Cargo. It supports crc32, image words and\nscoped tasks with capacity-one channels.
Use --stdlib numeric, --stdlib text, --stdlib bytes, --stdlib sequences or --stdlib maps to supply bundled modules.
Import each in your program, e.g. use: Text. The default build target is native.";

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn run(args: &[OsString]) -> Result<(), String> {
    if matches!(args, [arg] if arg == "--version" || arg == "-V") {
        println!("kforth {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if matches!(args, [arg] if arg == "--help" || arg == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let valid = |file: &OsString| !file.is_empty() && !file.as_encoded_bytes().starts_with(b"-");
    let (verb, file, options) = match args {
        [verb, rest @ ..] if verb == "repl" => ("repl", None, rest),
        [verb, file, rest @ ..] if (verb == "build" || verb == "check") && valid(file) => {
            (verb.to_str().unwrap(), Some(Path::new(file)), rest)
        }
        _ => return Err(HELP.into()),
    };
    let mut libraries = Vec::new();
    let mut target = None;
    for pair in options.chunks(2) {
        match pair {
            [flag, name] if (flag == "--lib" || flag == "--stdlib") && valid(name) => {
                libraries.push((flag, name));
            }
            [flag, t] if verb == "build" && flag == "--target" && target.is_none() => {
                target = Some(match t.to_str() {
                    Some("native") => Backend::Rust(Target::Native),
                    Some("wasm") => Backend::Rust(Target::Wasm),
                    Some("wasm-direct") => Backend::DirectWasm,
                    Some("wasi") => Backend::Rust(Target::Wasi),
                    _ => {
                        return Err(format!(
                            "Invalid build target: {}\n{HELP}",
                            t.to_string_lossy()
                        ));
                    }
                });
            }
            _ => return Err(HELP.into()),
        }
    }
    let files = libraries
        .into_iter()
        .map(|(flag, name)| {
            if flag == "--lib" {
                return read(Path::new(name));
            }
            name.to_str()
                .and_then(libraries::standard_module)
                .map(str::to_owned)
                .ok_or_else(|| format!("unknown standard module: {}", name.to_string_lossy()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let libs = files.iter().map(String::as_str).collect::<Vec<_>>();
    let Some(path) = file else {
        let mut session = Session::default();
        if !libs.is_empty() {
            session.run_with_libraries("", &libs)?;
        }
        return terminal::run(session).map_err(|e| e.to_string());
    };
    let root = read(path)?;
    let source = libraries::assemble(&root, &libs)?;
    finish(verb, path, &source, target)
}

fn finish(
    verb: &str,
    path: &Path,
    source: &libraries::Source<'_>,
    target: Option<Backend>,
) -> Result<(), String> {
    let module =
        kforth::check(source).map_err(|e| source.render(e, &path.display().to_string()))?;
    if verb == "check" {
        let count = module.words().len();
        let noun = if count == 1 { "word" } else { "words" };
        println!("Checked {} ({count} {noun})", path.display());
    } else {
        let artifact = build::run(
            path,
            &module,
            target.unwrap_or(Backend::Rust(Target::Native)),
        )?;
        println!("{}", artifact.display());
    }
    Ok(())
}
