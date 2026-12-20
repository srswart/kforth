//! Inspect an explicit set without resolving versions or executing the sources.
use kforth::packages;
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let paths: Vec<_> = env::args_os().skip(1).collect();
    if paths.is_empty() {
        eprintln!("usage: inspect_package <library.kfp>...");
        return ExitCode::FAILURE;
    }
    let packages = match packages::load(&paths) {
        Ok(packages) => packages,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    for package in packages {
        let m = package.manifest;
        println!("{} {} (kforth {})", m.name, m.version, m.language);
        for module in m.modules {
            let access = if module.public { "public" } else { "private" };
            println!("  {access} {} from {}", module.name, module.path);
        }
        for dep in m.requires {
            print!("  requires {} {}", dep.name, dep.version);
            for module in dep.modules {
                print!(" {}", module.value);
            }
            println!();
        }
    }
    ExitCode::SUCCESS
}
