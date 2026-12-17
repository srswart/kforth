use std::{ffi::OsString, fs, path::Path};

const HELP: &str = "Usage:
  kforth check <file.kf>
  kforth build <file.kf> [--target native|wasm|wasi]

Check a file's stack effects. Build targets are reserved for Phase 2.
The default build target is native.";

enum Command<'a> {
    Check,
    Build(&'a str),
}

pub fn run(args: &[OsString]) -> Result<(), String> {
    if matches!(args, [arg] if arg == "--help" || arg == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let [verb, file, options @ ..] = args else {
        return Err(HELP.into());
    };
    let command = match (verb.to_str(), options) {
        (Some("check"), []) => Command::Check,
        (Some("build"), []) => Command::Build("native"),
        (Some("build"), [flag, target]) if flag == "--target" => match target.to_str() {
            Some(name @ ("native" | "wasm" | "wasi")) => Command::Build(name),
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
    let _source = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    match command {
        Command::Check => Err("checking is not available yet".into()),
        Command::Build(target) => Err(format!("{target} build is not available yet")),
    }
}
