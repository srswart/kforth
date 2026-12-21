use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn xcrun() -> Command {
    let mut cmd = Command::new("/usr/bin/xcrun");
    cmd.args(["--sdk", "macosx"]);
    cmd
}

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
    if !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return Err("arm64-macos-direct builds require Apple Silicon macOS and the Apple Command Line Tools".into());
    }
    let _lock = super::lock_output(dir).map_err(|e| e.to_string())?;
    let dir = fs::canonicalize(dir).map_err(|e| e.to_string())?;
    let sdk = run(xcrun().arg("--show-sdk-path"))?;
    let sdk = std::str::from_utf8(&sdk)
        .map_err(|e| e.to_string())?
        .trim_end();
    let pending = dir.join("program.pending");
    fs::write(dir.join("words.s"), assembly).map_err(|e| e.to_string())?;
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
        fs::write(dir.join(name), contents).map_err(|e| e.to_string())?;
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    fs::write(
        dir.join("libkf_resource_v1.a"),
        include_bytes!(concat!(env!("OUT_DIR"), "/libkf_resource_v1.a")),
    )
    .map_err(|e| e.to_string())?;
    run(xcrun()
        .current_dir(&dir)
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
