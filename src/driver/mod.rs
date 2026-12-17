mod build;

use kforth::backend::Target;
use std::{ffi::OsString, fs, path::Path};

const HELP: &str = "Usage:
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
    let module = kforth::check(&source).map_err(|error| render(path, &source, error))?;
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

fn render(path: &Path, source: &str, error: kforth::Diagnostic) -> String {
    let (line, column) = coordinates(source, error.span.start);
    let token = &source[error.span];
    let location = if token.is_empty() {
        "end of file".into()
    } else {
        format!("`{token}`")
    };
    let mut message = format!(
        "{}:{line}:{column}: error at {location}: {}",
        path.display(),
        error.message
    );
    if let Some(site) = error.borrow_span {
        let (line, column) = coordinates(source, site.start);
        let kind = if &source[site] == "&mut" {
            "exclusive"
        } else {
            "shared"
        };
        message.push_str(&format!(
            "\n{}:{line}:{column}: note: {kind} borrow starts here",
            path.display()
        ));
    }
    message
}

fn coordinates(source: &str, offset: usize) -> (usize, usize) {
    let prefix = &source[..offset];
    let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
    let column = prefix.rsplit('\n').next().unwrap().chars().count() + 1;
    (line, column)
}
