// Package the runtime when building the compiler. Application builds only link the archive.
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    for input in [
        "crates/kforth-arm64-runtime",
        "crates/kforth-image",
        "src/bindings/crc32.rs",
        "src/runtime/storage.rs",
        "src/runtime/tasks.rs",
        "src/runtime/channel.rs",
        "Cargo.lock",
    ] {
        println!("cargo:rerun-if-changed={input}");
    }
    let target = env::var("TARGET").unwrap();
    println!("cargo:rustc-check-cfg=cfg(kf_direct_host)");
    if !matches!(
        target.as_str(),
        "aarch64-apple-darwin" | "aarch64-unknown-linux-gnu" | "x86_64-unknown-linux-gnu"
    ) {
        return;
    }
    println!("cargo:rustc-cfg=kf_direct_host");
    println!("cargo:rustc-env=KF_NATIVE_TRIPLE={target}");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // A separate target directory avoids contention with the enclosing compiler build.
    let dir = out.join("runtime-build");
    let mut cargo = Command::new(env::var_os("CARGO").unwrap());
    if target == "aarch64-apple-darwin" {
        cargo.env("MACOSX_DEPLOYMENT_TARGET", "13.0");
    }
    let status = cargo
        .args([
            "rustc",
            "--locked",
            "--offline",
            "-p",
            "kforth-arm64-runtime",
            "--lib",
            "--release",
            "--target",
            &target,
            "--target-dir",
        ])
        .arg(&dir)
        .args(["--crate-type", "staticlib"])
        .env("CARGO_PROFILE_RELEASE_PANIC", "abort")
        .env("CARGO_PROFILE_RELEASE_LTO", "fat")
        .env("CARGO_PROFILE_RELEASE_OPT_LEVEL", "s")
        .status()
        .expect("start Cargo for the native runtime");
    assert!(
        status.success(),
        "could not build the native runtime archive"
    );
    fs::copy(
        dir.join(target).join("release/libkforth_arm64_runtime.a"),
        out.join("libkf_resource_v2.a"),
    )
    .unwrap();
}
