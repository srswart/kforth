mod arm64_macos;
mod linux_direct;
#[cfg(kf_direct_host)]
mod native_publication;
use kforth::{backend::NativeMachine, optimizer::Level};
pub(super) use linux_direct::runtime_info as linux_runtime_info;

pub(super) fn arm64_runtime_info() -> Result<(), String> {
    arm64_macos::runtime_info()
}

use kforth::{
    backend::{CommandSteps, Contracts, Package, Target, emit_wasm_optimized, emit_with_steps},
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

pub(super) enum Backend {
    Rust(Target),
    DirectWasm,
    DirectArm64Macos,
    Linux(NativeMachine),
}

impl Backend {
    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Rust(t) => t.name(),
            Self::DirectArm64Macos => "arm64-macos-direct",
            Self::Linux(machine) => machine.name(),
            Self::DirectWasm => "wasm-direct",
        }
    }
}

/// The outer lock protects the selected artifact through the last probe.
pub(super) fn harness(
    input: &Path,
    module: &CheckedModule<'_>,
    backend: &Backend,
    level: Level,
) -> Result<(fs::File, PathBuf), String> {
    let parent = output_dir(input, &format!("test-{}", backend.name()))?;
    let parent = level_dir(parent, level);
    let lock = lock_output(&parent).map_err(|e| e.to_string())?;
    let dir = parent.join("harness");
    let file = match backend {
        Backend::Linux(machine) => {
            linux_direct::check_host(*machine)?;
            linux_direct::link(
                &dir,
                &kforth::backend::emit_native_tests_optimized(module, *machine, level)?,
                include_str!("../../backend/arm64_macos/probe.c"),
            )?
        }
        Backend::DirectArm64Macos => arm64_macos::link(
            &dir,
            &kforth::backend::emit_native_tests_optimized(module, NativeMachine::MacArm64, level)?,
            include_str!("../../backend/arm64_macos/probe.c"),
        )?,
        Backend::Rust(t) => build(&dir, &kforth::backend::emit_tests(module, *t)?, *t)?,
        Backend::DirectWasm => write_module(
            &dir,
            &kforth::backend::emit_wasm_tests_optimized(module, level)?,
        )
        .map_err(|e| e.to_string())?,
    };
    Ok((lock, file))
}

fn level_dir(dir: PathBuf, level: Level) -> PathBuf {
    if level == Level::One {
        dir.join("opt-1")
    } else {
        dir
    }
}

pub(super) fn run(
    input: &Path,
    module: &CheckedModule<'_>,
    backend: Backend,
    contracts: Contracts,
    override_steps: Option<CommandSteps>,
    level: Level,
) -> Result<PathBuf, String> {
    if override_steps.is_some()
        && matches!(backend, Backend::DirectWasm | Backend::Rust(Target::Wasm))
    {
        return Err("--steps requires a standalone command target".into());
    }
    let steps = override_steps.unwrap_or_default();
    let dir = level_dir(output_dir(input, backend.name())?, level);
    let dir = if contracts == Contracts::Trap {
        dir.join("contracts-trap")
    } else {
        dir
    };
    let dir = match steps {
        CommandSteps::Unlimited => dir,
        CommandSteps::Finite(n) => dir.join(format!("steps-{n}")),
    };
    let diagnostic = |e: String| format!("{}: {e}", input.display());
    match backend {
        Backend::Linux(machine) => {
            linux_direct::check_host(machine)?;
            let assembly =
                kforth::backend::emit_native_optimized(module, contracts, machine, steps, level)
                    .map_err(diagnostic)?;
            linux_direct::link(
                &dir,
                &assembly,
                include_str!("../../backend/arm64_macos/command.c"),
            )
        }
        Backend::DirectArm64Macos => {
            let assembly = kforth::backend::emit_native_optimized(
                module,
                contracts,
                NativeMachine::MacArm64,
                steps,
                level,
            )
            .map_err(diagnostic)?;
            arm64_macos::link(
                &dir,
                &assembly,
                include_str!("../../backend/arm64_macos/command.c"),
            )
        }
        Backend::Rust(target) => {
            let package = emit_with_steps(module, target, contracts, steps).map_err(diagnostic)?;
            build(&dir, &package, target)
        }
        Backend::DirectWasm => {
            let bytes = emit_wasm_optimized(module, contracts, level).map_err(diagnostic)?;
            write_module(&dir, &bytes).map_err(|e| format!("{}: {e}", dir.display()))
        }
    }
}

fn write_module(dir: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
    let _lock = lock_output(dir)?;
    let path = dir.join("program.wasm");
    let pending = dir.join("program.wasm.tmp");
    fs::write(&pending, bytes)?;
    fs::rename(pending, &path)?;
    std::path::absolute(path)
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

fn lock_output(dir: &Path) -> io::Result<fs::File> {
    fs::create_dir_all(dir)?;
    let lock = fs::File::create(dir.join("build.lock"))?;
    lock.lock()?;
    Ok(lock)
}

fn prepare(dir: &Path, package: &Package) -> io::Result<fs::File> {
    let lock = lock_output(dir)?;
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
