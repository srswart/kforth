//! Deterministic offline projects. Entry names are logical identifiers.
//! No import step extracts files, resolves paths on disk or executes the caller.
use super::{Input, LIMIT, Resolution, lockfile, manifest, resolution};
use crate::libraries;
use sha2::{Digest, Sha256};
use std::path::Path;

const MAGIC: &[u8] = b"kforth-bundle 1\n";
/// Maximum encoded length, including all headers and separators.
pub const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_ENTRIES: usize = 4096;
const MAX_PATH: usize = 512;
const MAX_HEADER: usize = MAX_PATH + 96;

/// A verified, self-contained snapshot. Only replace the active project on success.
#[derive(Debug)]
pub struct Project {
    caller: String,
    resolution: Resolution,
}

impl Project {
    pub(super) fn new(caller: String, resolution: Resolution) -> Result<Self, String> {
        resolution.assemble(&caller)?;
        Ok(Self { caller, resolution })
    }

    pub fn caller(&self) -> &str {
        &self.caller
    }

    pub fn resolution(&self) -> &Resolution {
        &self.resolution
    }

    pub fn assemble(&self) -> Result<libraries::Source<'_>, String> {
        self.resolution.assemble(&self.caller)
    }
}

fn check_entry(index: usize, path: &str) -> Result<(), String> {
    if index >= MAX_ENTRIES || path.len() > MAX_PATH {
        return Err("bundle entry count or path exceeds limit".into());
    }
    Ok(())
}

/// Export the caller and exactly the selected packages from an immutable resolution.
pub fn export(resolution: &Resolution, caller: &str) -> Result<Vec<u8>, String> {
    if caller.len() as u64 > LIMIT {
        return Err("main.kf exceeds 64 KiB limit".into());
    }
    reject_goals(&resolution.assemble(caller)?)?;
    let mut bytes = MAGIC.to_vec();
    let mut count = 0;
    let mut add = |path: &str, data: &str| -> Result<(), String> {
        check_entry(count, path)?;
        let line = format!("file {path} {} {:x}", data.len(), Sha256::digest(data));
        if bytes.len() + line.len() + data.len() + 2 > MAX_BYTES {
            return Err("bundle exceeds 8 MiB limit".into());
        }
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(b'\n');
        bytes.extend_from_slice(data.as_bytes());
        bytes.push(b'\n');
        count += 1;
        Ok(())
    };
    add("kforth.lock", resolution.lock_text())?;
    add("main.kf", caller)?;
    for p in resolution.packages() {
        add(
            &format!("manifests/{}.kfp", p.manifest.name),
            &p.manifest_text,
        )?;
    }
    for p in resolution.packages() {
        for (module, data) in p.manifest.modules.iter().zip(&p.sources) {
            add(
                &format!("sources/{}/{}", p.manifest.name, module.path),
                data,
            )?;
        }
    }
    Ok(bytes)
}

struct Reader<'a> {
    rest: &'a [u8],
    count: usize,
}

impl<'a> Reader<'a> {
    // Only consume the next expected file. There is no archive-derived path map
    // where an alias or a second spelling could replace an earlier entry.
    fn entry(&mut self, path: &str, limit: u64) -> Result<&'a str, String> {
        check_entry(self.count, path)?;
        let invalid = || format!("expected file entry {path}");
        let end = self
            .rest
            .iter()
            .take(MAX_HEADER + 1)
            .position(|&b| b == b'\n')
            .ok_or_else(invalid)?;
        let line = std::str::from_utf8(&self.rest[..end]).map_err(|_| invalid())?;
        let (length, checksum) = line
            .strip_prefix(&format!("file {path} "))
            .and_then(|s| s.split_once(' '))
            .ok_or_else(invalid)?;
        let len = length
            .parse::<usize>()
            .map_err(|_| format!("invalid length for {path}"))?;
        if length != len.to_string() || len as u64 > limit {
            return Err(format!("invalid or oversized length for {path}"));
        }
        let (body, rest) = self.rest[end + 1..]
            .split_at_checked(len)
            .ok_or_else(|| format!("truncated entry {path}"))?;
        self.rest = rest
            .strip_prefix(b"\n")
            .ok_or_else(|| format!("missing separator after {path}"))?;
        if checksum != format!("{:x}", Sha256::digest(body)) {
            return Err(format!("checksum mismatch for {path}"));
        }
        self.count += 1;
        std::str::from_utf8(body).map_err(|_| format!("invalid UTF-8 in {path}"))
    }
}

/// Rebuild the package graph against an independently obtained lock. The lock
/// covers dependencies only. Review or authenticate the caller before running it.
pub fn import(bytes: &[u8], expected_lock: &str) -> Result<Project, String> {
    if bytes.len() > MAX_BYTES {
        return Err("bundle exceeds 8 MiB limit".into());
    }
    if expected_lock.len() as u64 > lockfile::MAX_LOCK
        || !expected_lock.starts_with(lockfile::HEADER)
    {
        return Err("invalid or oversized expected lock".into());
    }
    let mut reader = Reader {
        rest: bytes
            .strip_prefix(MAGIC)
            .ok_or("expected kforth-bundle 1")?,
        count: 0,
    };
    if reader.entry("kforth.lock", lockfile::MAX_LOCK)? != expected_lock {
        return Err("embedded kforth.lock differs from expected lock".into());
    }
    let caller = reader.entry("main.kf", LIMIT)?;
    let roots: Vec<_> = expected_lock
        .lines()
        .filter_map(|s| s.strip_prefix("root "))
        .take(129)
        .collect();
    if (roots.is_empty() && expected_lock != lockfile::HEADER)
        || roots.len() > 128
        || !roots.iter().all(|s| manifest::package_name(s))
    {
        return Err("invalid roots in expected lock".into());
    }
    let pins = lockfile::pins(expected_lock)?;
    let mut paths = Vec::new();
    for &name in pins.keys() {
        if name.len() > MAX_PATH || !manifest::package_name(name) {
            return Err("invalid package name in expected lock".into());
        }
        paths.push(format!("manifests/{name}.kfp"));
    }
    let mut inputs = Vec::new();
    for ((&name, &version), path) in pins.iter().zip(&paths) {
        let text = reader.entry(path, LIMIT)?;
        let input = Input::from_text(Path::new(path), text.to_owned())?;
        if input.manifest.name != name || input.manifest.version != version {
            return Err(format!(
                "{path} does not declare pinned package {name} {version}"
            ));
        }
        inputs.push(input);
    }
    let resolution = resolution::select_inputs(&roots, inputs, Some(&pins), |input| {
        let dir = format!("sources/{}", input.manifest.name);
        input.load_with(Path::new(&dir), |module, remaining| {
            reader
                .entry(&format!("{dir}/{}", module.path), remaining)
                .map(str::to_owned)
        })
    })?;
    if !reader.rest.is_empty() {
        return Err("trailing entries or data after package sources".into());
    }
    let resolution = lockfile::verify_resolution(expected_lock, resolution)?;
    reject_goals(&resolution.assemble(caller)?)?;
    Project::new(caller.to_owned(), resolution)
}

fn reject_goals(source: &libraries::Source<'_>) -> Result<(), String> {
    if crate::synth::has_goals(source).map_err(|e| source.render(e, "root"))? {
        return Err("format 1 bundles cannot carry goal declarations".into());
    }
    Ok(())
}
