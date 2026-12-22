use std::{
    fs,
    path::{Path, PathBuf},
};
pub(super) const ARCHIVE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/libkf_resource_v2.a"));
pub(super) fn publish(
    dir: &Path,
    assembly: &str,
    entry: &str,
    archive: &[u8],
    link: impl FnOnce(&Path, &Path) -> Result<(), String>,
) -> Result<PathBuf, String> {
    let _lock = super::lock_output(dir).map_err(|e| e.to_string())?;
    let dir = fs::canonicalize(dir).map_err(|e| e.to_string())?;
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
    fs::write(stage.0.join("libkf_resource_v2.a"), archive).map_err(|e| e.to_string())?;
    link(&stage.0, &pending)?;
    let path = dir.join("program");
    fs::rename(pending, &path).map_err(|e| e.to_string())?;
    Ok(path)
}

struct Stage(PathBuf);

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

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
