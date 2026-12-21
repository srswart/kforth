use std::path::{Path, PathBuf};
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
use std::{fs, process::Command};

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const ARCHIVE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/libkf_resource_v1.a"));

pub(super) fn runtime_info() -> Result<(), String> {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        use sha2::{Digest, Sha256};
        println!(
            "{}",
            serde_json::json!({
                "abi": "kf_arm64_runtime_abi_v1",
                "target": "aarch64-apple-darwin",
                "deployment_target": "13.0",
                "archive_bytes": ARCHIVE.len(),
                "archive_sha256": format!("{:x}", Sha256::digest(ARCHIVE)),
            })
        );
        Ok(())
    }
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    Err("this compiler has no embedded Apple Silicon runtime".into())
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn xcrun(tool: &Path) -> Command {
    let mut cmd = Command::new(tool);
    cmd.args(["--sdk", "macosx"]);
    cmd
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn run(cmd: &mut Command) -> Result<Vec<u8>, String> {
    let output = cmd
        .output()
        .map_err(|e| format!("cannot start Apple toolchain: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "Apple toolchain failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(output.stdout)
}

pub(super) fn link(dir: &Path, assembly: &str, entry: &str) -> Result<PathBuf, String> {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        link_with(dir, assembly, entry, ARCHIVE, Path::new("/usr/bin/xcrun"))
    }
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    {
        let _ = (dir, assembly, entry);
        Err("arm64-macos-direct builds require Apple Silicon macOS and the Apple Command Line Tools".into())
    }
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn link_with(
    dir: &Path,
    assembly: &str,
    entry: &str,
    archive: &[u8],
    tool: &Path,
) -> Result<PathBuf, String> {
    let _lock = super::lock_output(dir).map_err(|e| e.to_string())?;
    let dir = fs::canonicalize(dir).map_err(|e| e.to_string())?;
    let sdk = run(xcrun(tool).arg("--show-sdk-path"))?;
    let sdk = std::str::from_utf8(&sdk)
        .map_err(|e| e.to_string())?
        .trim_end();
    // A terminated compiler can leave its linker alive. Give each invocation its own
    // inputs and destination so that child can never write the next client's binary.
    let stage = Stage::create(&dir).map_err(|e| e.to_string())?;
    let pending = stage.0.join("program.pending");
    fs::write(stage.0.join("words.s"), assembly).map_err(|e| e.to_string())?;
    for (name, contents) in [
        ("entry.c", entry),
        (
            "context.c",
            include_str!("../../backend/arm64_macos/context.c"),
        ),
        (
            "runtime.h",
            include_str!("../../backend/arm64_macos/runtime.h"),
        ),
    ] {
        fs::write(stage.0.join(name), contents).map_err(|e| e.to_string())?;
    }
    fs::write(stage.0.join("libkf_resource_v1.a"), archive).map_err(|e| e.to_string())?;
    run(xcrun(tool)
        .current_dir(&stage.0)
        .args([
            "clang",
            "-arch",
            "arm64",
            "-isysroot",
            sdk,
            "-mmacosx-version-min=13.0",
            "-std=c11",
            "words.s",
            "entry.c",
            "context.c",
            "libkf_resource_v1.a",
            "-Wl,-dead_strip",
            "-o",
        ])
        .arg(&pending))?;
    let path = dir.join("program");
    fs::rename(pending, &path).map_err(|e| e.to_string())?;
    Ok(path)
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
struct Stage(PathBuf);

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
impl Stage {
    fn create(parent: &Path) -> std::io::Result<Self> {
        use std::{
            os::unix::fs::DirBuilderExt,
            sync::atomic::{AtomicUsize, Ordering},
        };
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let path = parent.join(format!(
                ".link-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
    }
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(all(test, target_os = "macos", target_arch = "aarch64"))]
#[path = "../../../tests/arm64_macos/publication.rs"]
mod publication;
