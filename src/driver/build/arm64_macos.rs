use std::path::{Path, PathBuf};
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
use std::process::Command;

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
use super::native_publication::ARCHIVE;

pub(super) fn runtime_info() -> Result<(), String> {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        use sha2::{Digest, Sha256};
        println!(
            "{}",
            serde_json::json!({
                "abi": "kf_arm64_runtime_abi_v2",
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
    let sdk = run(xcrun(tool).arg("--show-sdk-path"))?;
    let sdk = std::str::from_utf8(&sdk)
        .map_err(|e| e.to_string())?
        .trim_end();
    super::native_publication::publish(dir, assembly, entry, archive, |stage, pending| {
        run(xcrun(tool)
            .current_dir(stage)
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
                "libkf_resource_v2.a",
                "-Wl,-dead_strip",
                "-o",
            ])
            .arg(pending))?;
        Ok(())
    })
}

#[cfg(all(test, target_os = "macos", target_arch = "aarch64"))]
#[path = "../../../tests/arm64_macos/publication.rs"]
mod publication;
