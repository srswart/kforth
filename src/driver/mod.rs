mod build;
#[cfg(not(target_arch = "wasm32"))]
mod cockpit;
mod help;
mod project;
#[cfg(not(target_arch = "wasm32"))]
mod provider;
mod solve;
mod terminal;
mod test;

use build::Backend;
use kforth::{backend::Target, libraries, repl::Session};
use std::{ffi::OsString, fs, path::Path};

const HELP: &str = "Usage:
  kforth --version
  kforth lsp [--stdio]
  kforth cockpit [--project DIR]
  kforth dap [--stdio]
  kforth repl [--lib module.kf | --stdlib NAME]...
  kforth solve <file.kf> | --project DIR [--goal NAME] [--offline | --model [PROFILE]] [--replay FILE]
  kforth model setup [--project DIR] [--port PORT] [--defaults | --list PROVIDER]
  kforth model inspect PROFILE [--check-access]   (from the configuration directory)
  kforth test <file.kf> [--seed U64] [--target native|wasm|wasi|wasm-direct|arm64-macos-direct|arm64-linux-direct|x86_64-linux-direct] [--lib module.kf | --stdlib NAME]...
  kforth check <file.kf> [--lib module.kf | --stdlib NAME]...
  kforth build <file.kf> [--contracts=off|trap] [--steps=N|unlimited] [--opt=0|1] [--target native|wasm|wasi|wasm-direct|arm64-macos-direct|arm64-linux-direct|x86_64-linux-direct] [--lib module.kf | --stdlib NAME]...
  kforth init [DIR [CALLER]]
  kforth project init [DIR [CALLER]]
  kforth project add DIR [--dependency] MANIFEST...
  kforth project lock|update|inspect DIR
  kforth project bundle DIR NEW.kfb
  kforth project inspect --bundle FILE.kfb --lock TRUSTED
  kforth check|build|test|repl --project DIR
  kforth check|build|test|repl --bundle FILE.kfb --lock TRUSTED

Caller and manifest paths are relative to DIR. Use --dependency for indirect packages.
Project reads require a matching kforth.lock. Starter projects include an empty lock.
Use --target after the project selection for build or test. Do not mix with --lib or --stdlib.
Project terminals load definitions. Enter main to run or .reload to reopen the project.

Use COMMAND --help for examples. Native REPL .ai and solve --model require external provider trust.
Tests always enforce contracts. Builds default to --contracts=off, including exports.
Tests default to the interpreter. Compiled tests use Node for Wasm and Wasmtime for WASI.
Print the resulting path on success. Native, wasm and wasi build through Cargo.
On Apple Silicon, arm64-macos-direct links portable kforth commands using the local Apple SDK.
Experimental wasm-direct builds integer programs with branches, loops, modules,
generated words, typed tokens, UTF-8 output, cells, buffers, strings, records and\nconcrete generic words without Cargo. It supports crc32, image words and\nscoped tasks with capacity-one channels.
Use --stdlib numeric, --stdlib text, --stdlib bytes, --stdlib sequences or --stdlib maps to supply bundled modules.
Import each in your program, e.g. use: Text. The default build target is native.";

#[derive(Default)]
struct Options {
    level: Option<kforth::optimizer::Level>,
    target: Option<Backend>,
    seed: Option<u64>,
    steps: Option<kforth::backend::CommandSteps>,
    contracts: Option<kforth::backend::Contracts>,
}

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
    if let Some((last, command)) = args.split_last()
        && (last == "--help" || last == "-h")
    {
        return help::show(command);
    }
    if let [verb, command @ ..] = args
        && verb == "help"
    {
        return help::show(command);
    }
    if args.first().is_some_and(|verb| verb == "init") {
        return project::manage(args);
    }
    let Some((command, args)) = args.split_first() else {
        return Err(HELP.into());
    };
    let verb = command.to_str().ok_or(HELP)?;
    #[cfg(not(target_arch = "wasm32"))]
    if verb == "cockpit" {
        return cockpit::run(args);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if verb == "dap" && (args.is_empty() || matches!(args, [flag] if flag == "--stdio")) {
        return kforth::tooling::dap::run().map_err(|e| e.to_string());
    }
    #[cfg(not(target_arch = "wasm32"))]
    if verb == "lsp" && (args.is_empty() || matches!(args, [flag] if flag == "--stdio")) {
        return kforth::tooling::lsp::run().map_err(|e| e.to_string());
    }
    #[cfg(not(target_arch = "wasm32"))]
    if verb == "model" {
        if let [action, rest @ ..] = args
            && action == "setup"
        {
            return provider::setup::cli(rest);
        }
        let [action, name, rest @ ..] = args else {
            return Err(HELP.into());
        };
        if action != "inspect"
            || !valid(name)
            || !(rest.is_empty() || matches!(rest, [f] if f=="--check-access"))
        {
            return Err(HELP.into());
        }
        return provider::Client::inspect(
            Path::new("."),
            name.to_str().ok_or(HELP)?,
            !rest.is_empty(),
        );
    }
    if verb == "build"
        && let [flag, target] = args
        && flag == "--runtime-info"
    {
        match target.to_str() {
            Some("arm64-linux-direct") => {
                return build::linux_runtime_info(kforth::backend::NativeMachine::LinuxArm64);
            }
            Some("x86_64-linux-direct") => {
                return build::linux_runtime_info(kforth::backend::NativeMachine::LinuxX86_64);
            }
            _ => {}
        }
    }
    if verb == "build"
        && matches!(args, [flag, target] if flag == "--runtime-info" && target == "arm64-macos-direct")
    {
        return build::arm64_runtime_info();
    }
    if verb == "solve" {
        return solve::run(args);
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
    let mut opts = Options::default();
    let mut options = options.iter();
    while let Some(flag) = options.next() {
        if let Some(raw) = flag.to_str().and_then(|s| s.strip_prefix("--opt=")) {
            if !matches!(verb, "build" | "test") || opts.level.is_some() {
                return Err("--opt applies once per direct build or compiled test".into());
            }
            opts.level = Some(match raw {
                "0" => kforth::optimizer::Level::Zero,
                "1" => kforth::optimizer::Level::One,
                _ => return Err("--opt requires 0 or 1".into()),
            });
            continue;
        }
        if let Some(raw) = flag.to_str().and_then(|s| s.strip_prefix("--steps=")) {
            use kforth::backend::CommandSteps;
            if verb != "build" || opts.steps.is_some() {
                return Err("--steps applies once per command build".into());
            }
            opts.steps = Some(if raw == "unlimited" {
                CommandSteps::Unlimited
            } else {
                let invalid = "--steps requires unlimited or an unsigned decimal 64-bit integer";
                if !raw.bytes().all(|c| c.is_ascii_digit()) {
                    return Err(invalid.into());
                }
                CommandSteps::Finite(raw.parse().map_err(|_| invalid)?)
            });
            continue;
        }
        if let Some(mode) = flag.to_str().and_then(|s| s.strip_prefix("--contracts=")) {
            if verb != "build" || opts.contracts.is_some() {
                return Err(HELP.into());
            }
            opts.contracts = Some(match mode {
                "trap" => kforth::backend::Contracts::Trap,
                "off" => kforth::backend::Contracts::Off,
                _ => return Err(HELP.into()),
            });
            continue;
        }
        let value = options.next().ok_or(HELP)?;
        match (flag, value) {
            (flag, value) if verb == "test" && flag == "--seed" && opts.seed.is_none() => {
                let raw = value
                    .to_str()
                    .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
                    .ok_or(HELP)?;
                opts.seed = Some(raw.parse().map_err(|_| HELP)?);
            }
            (flag, name)
                if selection.is_none()
                    && (flag == "--lib" || flag == "--stdlib")
                    && valid(name) =>
            {
                libraries.push((flag, name));
            }
            (flag, t)
                if matches!(verb, "build" | "test")
                    && flag == "--target"
                    && opts.target.is_none() =>
            {
                opts.target = Some(match t.to_str() {
                    Some("native") => Backend::Rust(Target::Native),
                    Some("wasm") => Backend::Rust(Target::Wasm),
                    Some("arm64-macos-direct") => Backend::DirectArm64Macos,
                    Some("arm64-linux-direct") => {
                        Backend::Linux(kforth::backend::NativeMachine::LinuxArm64)
                    }
                    Some("x86_64-linux-direct") => {
                        Backend::Linux(kforth::backend::NativeMachine::LinuxX86_64)
                    }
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
    if opts.level.is_some() && matches!(opts.target, None | Some(Backend::Rust(_))) {
        return Err("--opt requires an explicit direct target".into());
    }
    if let Some(input) = selection {
        return input.run(verb, opts);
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
        return terminal::run(session, None, Path::new(".")).map_err(|e| e.to_string());
    };
    let root = read(path)?;
    let source = libraries::assemble(&root, &libs)?;
    finish(verb, path, path, &source, opts)
}

fn finish(
    verb: &str,
    path: &Path,
    build_key: &Path,
    source: &libraries::Source<'_>,
    opts: Options,
) -> Result<(), String> {
    let dir = if build_key != path {
        build_key
    } else {
        path.parent().unwrap_or(Path::new("."))
    };
    let render = |e| source.render(e, &path.display().to_string());
    let solutions =
        kforth::synth::Solutions::load(source, &dir.join(kforth::synth::FILE)).map_err(render)?;
    let module = solutions.verify(source).map_err(render)?;
    if verb == "test" {
        return test::run(
            &module,
            source,
            path,
            build_key,
            opts.target,
            opts.seed.unwrap_or(kforth::DEFAULT_SEED),
            opts.level.unwrap_or_default(),
        );
    }
    if verb == "check" {
        let count = module.words().len();
        let noun = if count == 1 { "word" } else { "words" };
        println!("Checked {} ({count} {noun})", path.display());
    } else {
        let artifact = build::run(
            build_key,
            &module,
            opts.target.unwrap_or(Backend::Rust(Target::Native)),
            opts.contracts.unwrap_or_default(),
            opts.steps,
            opts.level.unwrap_or_default(),
        )?;
        println!("{}", artifact.display());
    }
    Ok(())
}
