mod build;
mod terminal;

use kforth::backend::Target;
use std::{ffi::OsString, fs, path::Path};

const HELP: &str = "Usage:
  kforth repl
  kforth check <file.kf>
  kforth build <file.kf> [--target native|wasm|wasi]

Check stack effects or build through Cargo and print the resulting path.
The default build target is native.";

enum Command {
    Check,
    Build(Target),
}

pub fn run(args: &[OsString]) -> Result<(), String> {
    if matches!(args, [arg] if arg == "--help" || arg == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    if matches!(args, [arg] if arg == "repl") {
        return terminal::run().map_err(|e| e.to_string());
    }
    let [verb, file, options @ ..] = args else {
        return Err(HELP.into());
    };
    let command = match (verb.to_str(), options) {
        (Some("check"), []) => Command::Check,
        (Some("build"), []) => Command::Build(Target::Native),
        (Some("build"), [flag, target]) if flag == "--target" => match target.to_str() {
            Some("native") => Command::Build(Target::Native),
            Some("wasm") => Command::Build(Target::Wasm),
            Some("wasi") => Command::Build(Target::Wasi),
            _ => {
                return Err(format!(
                    "Invalid build target: {}\n{HELP}",
                    target.to_string_lossy()
                ));
            }
        },
        _ => return Err(HELP.into()),
    };
    if file.is_empty() || file.as_encoded_bytes().starts_with(b"-") {
        return Err(HELP.into());
    }
    let path = Path::new(file);
    let source = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let module = kforth::check(&source)
        .map_err(|error| error.render(&path.display().to_string(), &source))?;
    match command {
        Command::Check => {
            let count = module.words().len();
            let noun = if count == 1 { "word" } else { "words" };
            println!("Checked {} ({count} {noun})", path.display());
            Ok(())
        }
        Command::Build(target) => {
            let artifact = build::run(path, &module, target)?;
            println!("{}", artifact.display());
            Ok(())
        }
    }
}
