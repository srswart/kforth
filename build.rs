// Package the development archive at compiler build time. Application builds only link it.
use std::{env, path::PathBuf, process::Command};
fn main() {
    for input in [
        "crates/kforth-arm64-runtime/src",
        "src/runtime/storage.rs",
        "src/runtime/tasks.rs",
    ] {
        println!("cargo:rerun-if-changed={input}");
    }
    if env::var("TARGET").unwrap() != "aarch64-apple-darwin" {
        return;
    }
    let archive = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("libkf_resource_v1.a");
    let status = Command::new(env::var_os("RUSTC").unwrap())
        .args([
            "--edition=2024",
            "--crate-name=kf_resource_v1",
            "--crate-type=staticlib",
            "--target=aarch64-apple-darwin",
            "-Copt-level=s",
            "-Cpanic=abort",
            "-Clto=fat",
            "crates/kforth-arm64-runtime/src/lib.rs",
            "-o",
        ])
        .arg(archive)
        .env("MACOSX_DEPLOYMENT_TARGET", "13.0")
        .status()
        .expect("start rustc for the ARM64 runtime");
    assert!(
        status.success(),
        "could not build the ARM64 runtime archive"
    );
}
