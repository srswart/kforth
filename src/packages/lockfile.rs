//! Canonical package lock. The file never supplies a filesystem path.
use super::{Package, Resolution, read_bounded, resolution::select};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};

pub(super) const HEADER: &str = "kforth-lock 1 sha256\n";
pub(crate) const MAX_LOCK: u64 = 4 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockMode {
    /// Resolve once. Refuse to overwrite any existing file.
    Create,
    /// Verify the exact recorded versions and bytes, with no writes.
    Locked,
    /// Explicitly recompute and replace an existing kforth lock.
    Update,
}

pub(super) fn render(roots: &BTreeSet<&str>, packages: &[Package]) -> Result<String, String> {
    let mut out = HEADER.to_string();
    for name in roots {
        writeln!(out, "root {name}").unwrap();
    }
    let versions: BTreeMap<_, _> = packages
        .iter()
        .map(|p| (&p.manifest.name, &p.manifest.version))
        .collect();
    for package in packages {
        let m = &package.manifest;
        writeln!(
            out,
            "package {} {} {}",
            m.name,
            m.version,
            digest(&package.manifest_text)
        )
        .unwrap();
        for (module, text) in m.modules.iter().zip(&package.sources) {
            let access = if module.public { "public" } else { "private" };
            writeln!(
                out,
                "  {access} {} {} {}",
                module.name,
                module.path,
                digest(text)
            )
            .unwrap();
        }
        for dep in &m.requires {
            write!(out, "  requires {} {}", dep.name, versions[&dep.name]).unwrap();
            for module in &dep.modules {
                write!(out, " {}", module.value).unwrap();
            }
            out.push('\n');
        }
        if out.len() as u64 > MAX_LOCK {
            return Err("lock exceeds 4 MiB".into());
        }
    }
    Ok(out)
}

// Only the pins guide selection. Comparing the complete regenerated lock
// also checks the roots, every source line, edges, hashes and canonical order.
fn verify<P: AsRef<Path>>(saved: &str, roots: &[&str], paths: &[P]) -> Result<Resolution, String> {
    let pins = pins(saved)?;
    let resolution = select(roots, paths, Some(&pins))?;
    verify_resolution(saved, resolution)
}

pub(super) fn pins(saved: &str) -> Result<BTreeMap<&str, &str>, String> {
    let mut pins = BTreeMap::new();
    for line in saved.lines().filter(|l| l.starts_with("package ")) {
        let mut fields = line.split(' ').skip(1);
        let (Some(name), Some(v)) = (fields.next(), fields.next()) else {
            return Err("invalid package pin".into());
        };
        if pins.len() >= 128 || pins.insert(name, v).is_some() {
            return Err("too many or duplicate package pins".into());
        }
    }
    Ok(pins)
}

pub(super) fn verify_resolution(saved: &str, resolution: Resolution) -> Result<Resolution, String> {
    if saved != resolution.lock_text() {
        let mut current = "roots";
        let mut old = saved.split_inclusive('\n');
        for line in resolution.lock_text().split_inclusive('\n') {
            if let Some(rest) = line.strip_prefix("package ") {
                current = rest.split(' ').next().unwrap();
            }
            if old.next() != Some(line) {
                return Err(format!(
                    "stale lock for {current}: expected {}",
                    line.trim()
                ));
            }
        }
        return Err("unexpected trailing lock data".into());
    }
    Ok(resolution)
}

/// Create, verify or explicitly update a lock from an explicit local catalog.
/// The returned snapshot is the same one used to compute the lock.
pub fn lock<P: AsRef<Path>>(
    path: &Path,
    mode: LockMode,
    roots: &[&str],
    paths: &[P],
) -> Result<Resolution, String> {
    let error = |e: io::Error| format!("{}: {e}", path.display());
    if mode == LockMode::Create {
        if path.try_exists().map_err(error)? {
            return Err(format!("{} already exists", path.display()));
        }
    } else {
        let saved = read_lock(path).map_err(error)?;
        if lines(&saved, HEADER).is_err() {
            return Err(format!(
                "{}: expected a format 1 kforth lock",
                path.display()
            ));
        }
        if mode == LockMode::Locked {
            return verify(&saved, roots, paths)
                .map_err(|e| format!("{}: locked check failed: {e}", path.display()));
        }
    }
    let resolution = select(roots, paths, None)?;
    publish(path, mode, resolution.lock_text().as_bytes()).map_err(error)?;
    Ok(resolution)
}

pub(super) fn publish(path: &Path, mode: LockMode, bytes: &[u8]) -> io::Result<()> {
    commit(path, mode, bytes, || Ok(()))
}

pub(crate) fn read_lock(path: &Path) -> io::Result<String> {
    read_bounded(path, MAX_LOCK, "lock exceeds 4 MiB")
}

pub(crate) fn lines<'a>(
    text: &'a str,
    header: &str,
) -> Result<impl Iterator<Item = &'a str>, String> {
    if text.len() as u64 > MAX_LOCK || text.contains('\r') || !text.ends_with('\n') {
        return Err("invalid lock size or line endings".into());
    }
    Ok(text
        .strip_prefix(header)
        .ok_or("unexpected lock header")?
        .lines())
}

pub(crate) fn digest(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub(crate) fn commit(
    path: &Path,
    mode: LockMode,
    bytes: &[u8],
    before: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    commit_with_permissions(path, mode, bytes, None, before)
}

pub(crate) fn commit_with_permissions(
    path: &Path,
    mode: LockMode,
    bytes: &[u8],
    permissions: Option<fs::Permissions>,
    before: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_file_name(format!(".kforth-{}-{id}.tmp", std::process::id()));
    let mut file = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    let result = (|| {
        file.write_all(bytes)?;
        if let Some(permissions) = permissions {
            file.set_permissions(permissions)?;
        }
        file.sync_all()?;
        drop(file);
        before()?;
        if mode == LockMode::Create {
            // Publish without clobbering a concurrent creator.
            fs::hard_link(&tmp, path)
        } else {
            fs::rename(&tmp, path)
        }
    })();
    if mode == LockMode::Create || result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_headers_and_interrupted_publication() {
        let lib = format!("{HEADER}root demo\n");
        assert_eq!(
            lines(&lib, HEADER).unwrap().collect::<Vec<_>>(),
            ["root demo"]
        );
        for bad in [
            "kforth-solve 1 sha256\n",
            "kforth-lock 1 sha256\r\n",
            "kforth-lock 1 sha256\nroot demo",
        ] {
            assert!(lines(bad, HEADER).is_err());
        }
        let dir = std::env::temp_dir().join(format!("kf-atomic-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("kforth.lock");
        publish(&path, LockMode::Create, lib.as_bytes()).unwrap();
        assert!(
            commit(&path, LockMode::Update, b"new", || Err(io::Error::other(
                "cancelled"
            )))
            .is_err()
        );
        assert_eq!(read_lock(&path).unwrap(), lib);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_file(&path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
