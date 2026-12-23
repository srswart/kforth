//! Explicit local projects. The trusted directory is the base for all recorded
//! paths, including shared packages in sibling directories. No discovery.
use super::{Input, LIMIT, LockMode, Resolution, bundle, lock, lockfile, manifest, read_bounded};
use std::{
    fs,
    path::{Path, PathBuf},
};

const FILE: &str = "kforth.project";

fn text(path: &Path, limit: u64) -> Result<String, String> {
    read_bounded(path, limit, "input exceeds size limit")
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Atomically publish an edit to a regular project text file if its contents
/// still match the revision the editor read. Preserve existing permissions.
pub fn publish_text_edit(
    path: &Path,
    previous: Option<&str>,
    replacement: &str,
) -> std::io::Result<()> {
    use std::io::{self, Error};
    let file = previous.map(|_| fs::File::open(path)).transpose()?;
    if let Some(f) = &file {
        f.try_lock()
            .map_err(|_| Error::other("file busy; retry the edit"))?;
    }
    let permissions = file
        .as_ref()
        .map(|f| f.metadata().map(|m| m.permissions()))
        .transpose()?;
    let mode = if previous.is_some() {
        LockMode::Update
    } else {
        LockMode::Create
    };
    lockfile::commit_with_permissions(path, mode, replacement.as_bytes(), permissions, || {
        if let Some(old) = previous
            && read_bounded(path, old.len() as u64, "project file grew")? != old
        {
            return Err(io::Error::other("project file changed; retry the edit"));
        }
        Ok(())
    })
}

fn relative(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && !s.contains(['\0', '\n', '\r']) && Path::new(s).is_relative()
}

struct Spec<'a> {
    caller: &'a str,
    roots: Vec<&'a str>,
    files: Vec<&'a str>,
}

fn parse<'a>(path: &Path, data: &'a str) -> Result<Spec<'a>, String> {
    let mut spec = Spec {
        caller: "",
        roots: vec![],
        files: vec![],
    };
    let mut version = false;
    for (i, line) in data.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once(' ').unwrap_or((line, ""));
        match key {
            "format" if !version && value == "1" => version = true,
            "caller" if spec.caller.is_empty() && relative(value) => spec.caller = value,
            "root"
                if manifest::package_name(value)
                    && !spec.roots.contains(&value)
                    && spec.roots.len() < 128 =>
            {
                spec.roots.push(value)
            }
            "manifest"
                if relative(value) && !spec.files.contains(&value) && spec.files.len() < 128 =>
            {
                spec.files.push(value)
            }
            _ => {
                return Err(format!(
                    "{}:{}: invalid, duplicate or excessive project field {key}",
                    path.display(),
                    i + 1
                ));
            }
        }
    }
    if !version || spec.caller.is_empty() {
        return Err(format!(
            "{}: expected format 1 and one caller",
            path.display()
        ));
    }
    Ok(spec)
}

fn write(path: &Path, mode: LockMode, data: &[u8]) -> Result<(), String> {
    lockfile::publish(path, mode, data).map_err(|e| format!("{}: {e}", path.display()))
}

fn save(path: &Path, mode: LockMode, data: &str) -> Result<(), String> {
    if data.len() as u64 > LIMIT {
        return Err("project exceeds 64 KiB".into());
    }
    parse(path, data)?;
    write(path, mode, data.as_bytes())
}

/// Publish the project descriptor last. A retry can reuse the starter files
/// after an interruption, and creation never replaces existing user data.
pub fn starter(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if dir.join(FILE).symlink_metadata().is_ok() {
        return Err(format!("{} already exists", dir.join(FILE).display()));
    }
    let caller = dir.join("main.kf");
    let lock = dir.join("kforth.lock");
    // An existing caller is adopted. Only the canonical empty lock can be reused.
    let existing_lock = match lockfile::read_lock(&lock) {
        Ok(saved) if saved == lockfile::HEADER => true,
        Ok(_) => {
            return Err(format!(
                "{} already contains package pins or incompatible data",
                lock.display()
            ));
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(e) => return Err(format!("{}: {e}", lock.display())),
    };
    if caller.try_exists().map_err(|e| e.to_string())? {
        text(&caller, LIMIT)?;
    } else {
        write(
            &caller,
            LockMode::Create,
            b": main ( -- i32 ) 42 ;\n\ntest: starter T{ main -> 42 }T ;\n",
        )?;
    }
    if !existing_lock {
        write(&lock, LockMode::Create, lockfile::HEADER.as_bytes())?;
    }
    init(dir, "main.kf")
}

/// Install a reference once so projects can retain their own annotations.
fn install_reference(path: &Path, bytes: &[u8]) -> Result<(), String> {
    match lockfile::publish(path, LockMode::Create, bytes) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && path.is_file() => Ok(()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn install_guide(dir: &Path) -> Result<(), String> {
    let references = dir.join("tech-direction");
    match fs::create_dir(&references) {
        Ok(()) => {}
        Err(e)
            if e.kind() == std::io::ErrorKind::AlreadyExists
                && references.symlink_metadata().is_ok_and(|m| m.is_dir()) => {}
        Err(e) => return Err(format!("{}: {e}", references.display())),
    }
    for (name, bytes) in [
        (
            "prototype-contract.md",
            include_bytes!("../../docs/tech-direction/prototype-contract.md").as_slice(),
        ),
        (
            "standard-library.md",
            include_bytes!("../../docs/tech-direction/standard-library.md").as_slice(),
        ),
        (
            "specifications-and-synthesis.md",
            include_bytes!("../../docs/tech-direction/specifications-and-synthesis.md").as_slice(),
        ),
    ] {
        install_reference(&references.join(name), bytes)?;
    }
    install_reference(
        &dir.join("llm-guide.md"),
        include_bytes!("../../docs/llm-guide.md"),
    )
}

/// Initialize a project around an existing caller, without overwriting metadata.
pub fn init(dir: &Path, caller: &str) -> Result<(), String> {
    if !relative(caller) {
        return Err("expected a relative caller path".into());
    }
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    text(&dir.join(caller), LIMIT)?;
    if dir.join(FILE).symlink_metadata().is_ok() {
        return Err(format!("{} already exists", dir.join(FILE).display()));
    }
    install_guide(dir)?;
    save(
        &dir.join(FILE),
        LockMode::Create,
        &format!("format 1\ncaller {caller}\n"),
    )
}

/// Add catalog candidates in one edit. Direct additions also name a root.
/// Adding another release of an existing root leaves its current pin alone.
pub fn add(dir: &Path, files: &[&str], direct: bool) -> Result<(), String> {
    let path = dir.join(FILE);
    let mut data = text(&path, LIMIT)?;
    let spec = parse(&path, &data)?;
    let mut roots: Vec<_> = spec.roots.iter().map(|s| s.to_string()).collect();
    if files.is_empty() || spec.files.len() + files.len() > 128 {
        return Err("expected 1 to 128 manifests in project".into());
    }
    if !data.ends_with('\n') {
        data.push('\n');
    }
    for file in files {
        if !relative(file) {
            return Err("expected a relative manifest path".into());
        }
        let name = Input::open(&dir.join(file))?.manifest.name;
        if direct && !roots.contains(&name) {
            data.push_str(&format!("root {name}\n"));
            roots.push(name);
        }
        data.push_str(&format!("manifest {file}\n"));
    }
    save(&path, LockMode::Update, &data)
}

/// Resolve only the dependency graph. The caller is outside the lock.
pub fn resolve(dir: &Path, mode: LockMode) -> Result<(PathBuf, Resolution), String> {
    let path = dir.join(FILE);
    let data = text(&path, LIMIT)?;
    let spec = parse(&path, &data)?;
    let paths: Vec<_> = spec.files.iter().map(|s| dir.join(s)).collect();
    let resolution = lock(&dir.join("kforth.lock"), mode, &spec.roots, &paths)?;
    Ok((dir.join(spec.caller), resolution))
}

/// Capture the verified dependencies and caller from one project selection.
pub fn open(dir: &Path) -> Result<(PathBuf, bundle::Project), String> {
    let (path, resolution) = resolve(dir, LockMode::Locked)?;
    let caller = text(&path, LIMIT)?;
    let project = bundle::Project::new(caller, resolution)?;
    Ok((path, project))
}

/// Pack an already locked project into a new file.
pub fn pack(dir: &Path, output: &Path) -> Result<(), String> {
    let (path, resolution) = resolve(dir, LockMode::Locked)?;
    let bytes = bundle::export(&resolution, &text(&path, LIMIT)?)?;
    write(output, LockMode::Create, &bytes)
}

/// Read only the two named files, with no fallback to a checkout or cache.
pub fn reopen(input: &Path, expected: &Path) -> Result<bundle::Project, String> {
    let trusted = text(expected, lockfile::MAX_LOCK)?;
    let data = text(input, bundle::MAX_BYTES as u64)?;
    bundle::import(data.as_bytes(), &trusted)
}
