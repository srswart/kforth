mod build;
mod project;
mod terminal;
mod test;

use build::Backend;
use kforth::{backend::Target, libraries, repl::Session};
use std::{ffi::OsString, fs, path::Path};

const HELP: &str = "Usage:
  kforth --version
  kforth lsp [--stdio]
  kforth dap [--stdio]
  kforth repl [--lib module.kf | --stdlib NAME]...
  kforth test <file.kf> [--target native|wasm|wasi|wasm-direct] [--lib module.kf | --stdlib NAME]...
  kforth check <file.kf> [--lib module.kf | --stdlib NAME]...
  kforth build <file.kf> [--target native|wasm|wasi|wasm-direct] [--lib module.kf | --stdlib NAME]...
  kforth project init DIR CALLER
  kforth project add DIR [--dependency] MANIFEST...
  kforth project lock|update|inspect DIR
  kforth project bundle DIR NEW.kfb
  kforth project inspect --bundle FILE.kfb --lock TRUSTED
  kforth check|build|test|repl --project DIR
  kforth check|build|test|repl --bundle FILE.kfb --lock TRUSTED

Caller and manifest paths are relative to DIR. Use --dependency for indirect packages.
Project reads require a matching kforth.lock. Only lock and update write pins.
Use --target after the project selection for build or test. Do not mix with --lib or --stdlib.
Project terminals load definitions. Enter main to run or .reload to reopen the project.

Tests default to the interpreter. Compiled tests use Node for Wasm and Wasmtime for WASI.
Print the resulting path on success. Native, wasm and wasi build through Cargo.
Experimental wasm-direct builds integer programs with branches, loops, modules,
generated words, typed tokens, UTF-8 output, cells, buffers, strings, records and\nconcrete generic words without Cargo. It supports crc32, image words and\nscoped tasks with capacity-one channels.
Use --stdlib numeric, --stdlib text, --stdlib bytes, --stdlib sequences or --stdlib maps to supply bundled modules.
Import each in your program, e.g. use: Text. The default build target is native.";

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn valid(file: &OsString) -> bool {
    !file.is_empty() && !file.as_encoded_bytes().starts_with(b"-")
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
    let Some((command, args)) = args.split_first() else {
        return Err(HELP.into());
    };
    let verb = command.to_str().ok_or(HELP)?;
    #[cfg(not(target_arch = "wasm32"))]
    if verb == "dap" && (args.is_empty() || matches!(args, [flag] if flag == "--stdio")) {
        return kforth::tooling::dap::run().map_err(|e| e.to_string());
    }
    #[cfg(not(target_arch = "wasm32"))]
    if verb == "lsp" && (args.is_empty() || matches!(args, [flag] if flag == "--stdio")) {
        return kforth::tooling::lsp::run().map_err(|e| e.to_string());
    }
    if verb == "project" {
        return project::manage(args);
    }
    if !matches!(verb, "check" | "build" | "test" | "repl") {
        return Err(HELP.into());
    }
    let (selection, file, options) = if let Some((selected, rest)) = project::Selection::parse(args)
    {
        (Some(selected), None, rest)
    } else if verb == "repl" {
        (None, None, args)
    } else if let [file, rest @ ..] = args
        && valid(file)
    {
        (None, Some(Path::new(file)), rest)
    } else {
        return Err(HELP.into());
    };

    let mut libraries = Vec::new();
    let mut target = None;
    for pair in options.chunks(2) {
        match pair {
            [flag, name]
                if selection.is_none()
                    && (flag == "--lib" || flag == "--stdlib")
                    && valid(name) =>
            {
                libraries.push((flag, name));
            }
            [flag, t]
                if matches!(verb, "build" | "test") && flag == "--target" && target.is_none() =>
            {
                target = Some(match t.to_str() {
                    Some("native") => Backend::Rust(Target::Native),
                    Some("wasm") => Backend::Rust(Target::Wasm),
                    Some("wasm-direct") => Backend::DirectWasm,
                    Some("wasi") => Backend::Rust(Target::Wasi),
                    _ => {
                        return Err(format!(
                            "Invalid {verb} target: {}\n{HELP}",
                            t.to_string_lossy()
                        ));
                    }
                });
            }
            _ => return Err(HELP.into()),
        }
    }
    if let Some(input) = selection {
        return input.run(verb, target);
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
        return terminal::run(session, None).map_err(|e| e.to_string());
    };
    let root = read(path)?;
    let source = libraries::assemble(&root, &libs)?;
    finish(verb, path, path, &source, target)
}

fn finish(
    verb: &str,
    path: &Path,
    build_key: &Path,
    source: &libraries::Source<'_>,
    target: Option<Backend>,
) -> Result<(), String> {
    let module =
        kforth::check(source).map_err(|e| source.render(e, &path.display().to_string()))?;
    if verb == "test" {
        return test::run(&module, source, path, build_key, target);
    }
    if verb == "check" {
        let count = module.words().len();
        let noun = if count == 1 { "word" } else { "words" };
        println!("Checked {} ({count} {noun})", path.display());
    } else {
        let artifact = build::run(
            build_key,
            &module,
            target.unwrap_or(Backend::Rust(Target::Native)),
        )?;
        println!("{}", artifact.display());
    }
    Ok(())
}
