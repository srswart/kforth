use kforth::{
    backend::{Package, Target, emit},
    checker::CheckedModule,
};
use serde_json::Value;
use std::{
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    io,
    path::{Path, PathBuf},
    process::Command,
};

pub(super) fn run(
    input: &Path,
    module: &CheckedModule<'_>,
    target: Target,
) -> Result<PathBuf, String> {
    let package = emit(module, target).map_err(|e| format!("{}: {e}", input.display()))?;
    build(&output_dir(input, target.name())?, &package, target)
}

fn output_dir(input: &Path, name: &str) -> Result<PathBuf, String> {
    let path = fs::canonicalize(input).map_err(|e| format!("{}: {e}", input.display()))?;
    let mut hash = DefaultHasher::new();
    path.hash(&mut hash);
    Ok(Path::new("target/kforth")
        .join(format!("{:016x}", hash.finish()))
        .join(name))
}

fn build(dir: &Path, package: &Package, target: Target) -> Result<PathBuf, String> {
    // Keep both the write and the build under one lock. Cargo's own lock alone
    // would allow a concurrent invocation to replace program.rs mid-build.
    let _lock = prepare(dir, package).map_err(|e| format!("{}: {e}", dir.display()))?;
    let output = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args([
            "build",
            "--release",
            "--frozen",
            "--message-format=json-render-diagnostics",
        ])
        .arg("--manifest-path")
        .arg(dir.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(dir.join("target"))
        .arg("--target")
        .arg(target.rust_target().unwrap_or("host-tuple"))
        .output()
        .map_err(|e| format!("could not start Cargo for {}: {e}", target.name()))?;

    if !output.status.success() {
        return Err(cargo_error(
            target,
            &String::from_utf8_lossy(&output.stderr),
        ));
    }
    let path = artifact(&output.stdout, target)?;
    if !path.is_file() {
        return Err(format!("Cargo output is missing: {}", path.display()));
    }
    Ok(path)
}

fn prepare(dir: &Path, package: &Package) -> io::Result<fs::File> {
    fs::create_dir_all(dir)?;
    let lock = fs::File::create(dir.join("build.lock"))?;
    lock.lock()?;
    for (name, contents) in [
        ("Cargo.toml", &package.manifest),
        ("Cargo.lock", &package.lockfile),
        ("program.rs", &package.source),
    ] {
        let path = dir.join(name);
        if fs::read_to_string(&path).as_ref().ok() != Some(contents) {
            fs::write(path, contents)?;
        }
    }
    Ok(lock)
}

fn cargo_error(target: Target, stderr: &str) -> String {
    let mut message = format!("Cargo failed for {}:\n{}", target.name(), stderr.trim());
    if let Some(triple) = target.rust_target()
        && (stderr.contains("E0463") || stderr.contains("target may not be installed"))
    {
        message.push_str(&format!(
            "\nInstall the target with `rustup target add {triple}`."
        ));
    } else if [
        "dependency",
        "failed to download",
        "no matching package",
        "offline",
        "lock file",
        "lockfile",
        "failed to select a version",
    ]
    .iter()
    .any(|hint| stderr.contains(hint))
    {
        message.push_str("\nCheck the compiler and workspace versions match. Prepare dependencies with `cargo fetch --locked` in the kforth workspace, then retry the offline build.");
    }
    message
}

fn artifact(messages: &[u8], target: Target) -> Result<PathBuf, String> {
    for line in messages
        .split(|&b| b == b'\n')
        .filter(|line| !line.is_empty())
    {
        let msg: Value = serde_json::from_slice(line)
            .map_err(|e| format!("invalid Cargo build message: {e}"))?;
        if msg["reason"] != "compiler-artifact" || msg["target"]["name"] != "program" {
            continue;
        }
        let kind = msg["target"]["kind"][0].as_str();
        let path = match (target, kind) {
            (Target::Wasm, Some("cdylib")) => msg["filenames"].as_array().and_then(|files| {
                files
                    .iter()
                    .filter_map(Value::as_str)
                    .find(|path| path.ends_with(".wasm"))
            }),
            (Target::Native | Target::Wasi, Some("bin")) => msg["executable"].as_str(),
            _ => None,
        };
        if let Some(path) = path {
            return Ok(PathBuf::from(path));
        }
    }
    Err(format!("Cargo reported no {} artifact", target.name()))
}

#[cfg(test)]
mod tests;
