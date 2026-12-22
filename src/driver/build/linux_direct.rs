use kforth::backend::NativeMachine;
use std::path::{Path, PathBuf};

pub(super) fn check_host(machine: NativeMachine) -> Result<(), String> {
    if cfg!(all(kf_direct_host, target_os = "linux"))
        && matches!(
            (std::env::consts::ARCH, machine),
            ("aarch64", NativeMachine::LinuxArm64) | ("x86_64", NativeMachine::LinuxX86_64)
        )
    {
        Ok(())
    } else {
        Err(format!(
            "{} requires a matching 64-bit GNU/Linux compiler host",
            machine.name()
        ))
    }
}

pub(in crate::driver) fn runtime_info(machine: NativeMachine) -> Result<(), String> {
    check_host(machine)?;
    #[cfg(kf_direct_host)]
    {
        use sha2::{Digest, Sha256};
        let archive = super::native_publication::ARCHIVE;
        println!(
            "{}",
            serde_json::json!({"abi":"kf_linux_runtime_abi_v2","target":env!("KF_NATIVE_TRIPLE"),"archive_sha256":format!("{:x}",Sha256::digest(archive)),"archive_bytes":archive.len()})
        );
    }
    Ok(())
}

#[cfg(all(kf_direct_host, target_os = "linux"))]
pub(super) fn link(dir: &Path, assembly: &str, entry: &str) -> Result<PathBuf, String> {
    link_with(
        dir,
        assembly,
        entry,
        super::native_publication::ARCHIVE,
        Path::new("/usr/bin/cc"),
    )
}

#[cfg(all(kf_direct_host, target_os = "linux"))]
fn link_with(
    dir: &Path,
    assembly: &str,
    entry: &str,
    archive: &[u8],
    tool: &Path,
) -> Result<PathBuf, String> {
    super::native_publication::publish(dir, assembly, entry, archive, |stage, pending| {
        if !tool.is_file() {
            return Err(format!(
                "cannot start GNU/Linux C toolchain: missing {}",
                tool.display()
            ));
        }
        let output = std::process::Command::new(tool)
            .current_dir(stage)
            .args([
                "-std=c11",
                "-fPIE",
                "-pie",
                "words.s",
                "entry.c",
                "context.c",
                "libkf_resource_v2.a",
                "-pthread",
                "-ldl",
                "-lm",
                "-Wl,--gc-sections,-z,noexecstack",
                "-o",
            ])
            .arg(pending)
            .output()
            .map_err(|e| format!("cannot start GNU/Linux C toolchain: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "GNU/Linux link failed ({}): {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        Ok(())
    })
}

#[cfg(not(all(kf_direct_host, target_os = "linux")))]
pub(super) fn link(_: &Path, _: &str, _: &str) -> Result<PathBuf, String> {
    Err("GNU/Linux linker is unavailable on this host".into())
}

#[cfg(all(test, kf_direct_host, target_os = "linux"))]
#[path = "../../../tests/arm64_macos/publication.rs"]
mod publication;
