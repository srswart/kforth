//! Exercise the package API without changing the kforth CLI.
use kforth::packages::{LockMode, lock};
use std::{env, path::Path, process::ExitCode};

const USAGE: &str =
    "usage: lock_packages <create|locked|update> <lockfile> <root,root,...> <manifest.kfp>...";

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let mode = match args.next().as_deref().and_then(|s| s.to_str()) {
        Some("create") => LockMode::Create,
        Some("locked") => LockMode::Locked,
        Some("update") => LockMode::Update,
        _ => return Err(USAGE.into()),
    };
    let path = args.next().ok_or(USAGE)?;
    let names = args.next().ok_or(USAGE)?;
    let roots: Vec<_> = names.to_str().ok_or(USAGE)?.split(',').collect();
    let candidates: Vec<_> = args.collect();
    if candidates.is_empty() {
        return Err(USAGE.into());
    }
    let result = lock(Path::new(&path), mode, &roots, &candidates)?;
    print!("{}", result.lock_text());
    Ok(())
}

fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
