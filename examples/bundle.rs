//! Pack a locked checkout or inspect a bundle offline without executing it.
use kforth::packages::{LockMode, bundle, lock};
use std::{
    env, fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

const USAGE: &str =
    "usage: bundle pack <lock> <caller.kf> <new.kfb> <root,root,...> <manifest.kfp>...
       bundle inspect <trusted-lock> <bundle.kfb>";

fn read(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let error = |e: std::io::Error| format!("{}: {e}", path.display());
    if !fs::symlink_metadata(path).map_err(error)?.is_file() {
        return Err(format!("{}: expected a regular file", path.display()));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(error)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(error)?;
    if bytes.len() > limit {
        return Err(format!("{} exceeds byte limit", path.display()));
    }
    Ok(bytes)
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let mode = args.next().ok_or(USAGE)?;
    let paths = args.map(PathBuf::from).collect::<Vec<_>>();
    match (mode.to_str(), paths.as_slice()) {
        (Some("pack"), [expected, caller, output, names, manifests @ ..])
            if !manifests.is_empty() =>
        {
            let roots = names.to_str().ok_or(USAGE)?.split(',').collect::<Vec<_>>();
            let snapshot = lock(expected, LockMode::Locked, &roots, manifests)?;
            let text = String::from_utf8(read(caller, 64 * 1024)?).map_err(|e| e.to_string())?;
            let data = bundle::export(&snapshot, &text)?;
            let error = |e: std::io::Error| format!("{}: {e}", output.display());
            let mut file = fs::File::create_new(output).map_err(error)?;
            if let Err(e) = file.write_all(&data).and_then(|()| file.sync_all()) {
                drop(file);
                let _ = fs::remove_file(output);
                return Err(error(e));
            }
        }
        (Some("inspect"), [expected, input]) => {
            let trusted =
                String::from_utf8(read(expected, 4 * 1024 * 1024)?).map_err(|e| e.to_string())?;
            let data = read(input, bundle::MAX_BYTES)?;
            let project = bundle::import(&data, &trusted)?;
            for p in project.resolution().packages() {
                println!("{} {}", p.manifest.name, p.manifest.version);
            }
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
