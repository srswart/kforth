use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn build(dir: &Path, name: &str) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kforth"));
    cmd.current_dir(dir).args(["build", name]);
    cmd
}

fn success(cmd: &mut Command) -> PathBuf {
    let result = cmd.output().unwrap();
    assert!(result.status.success(), "{result:?}");
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 1);
    let path = PathBuf::from(stdout.trim_end());
    assert!(path.is_file(), "{path:?}");
    path
}

#[test]
fn native_builds_run_in_isolation_and_fail_closed() {
    let dir = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("test builds {}", std::process::id()));
    let a = "first/math.kf";
    let b = "second/math.kf";
    for name in [a, b] {
        fs::create_dir_all(dir.join(name).parent().unwrap()).unwrap();
    }
    fs::write(dir.join(a), include_str!("../examples/math.kf")).unwrap();
    fs::write(dir.join(b), ": main ( -- i32 ) 2147483647 1 + -1 * ;").unwrap();
    let math = success(&mut build(&dir, a));
    let other = success(build(&dir, b).args(["--target", "native"]));
    assert_ne!(math, other);
    for (path, expected) in [(&math, "49\n"), (&other, "-2147483648\n")] {
        assert!(path.starts_with(dir.join("target/kforth").canonicalize().unwrap()));
        let result = Command::new(path).output().unwrap();
        assert!(result.status.success());
        assert_eq!(result.stdout, expected.as_bytes());
    }

    let failed = build(&dir, a)
        .env("RUSTC", dir.join("missing-rustc"))
        .output()
        .unwrap();
    assert!(!failed.status.success());
    assert!(failed.stdout.is_empty());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("Cargo"));
    fs::write(dir.join(a), ": main ( -- i32 ) 1 + ;").unwrap();
    let invalid = build(&dir, a)
        .env("CARGO", "missing-cargo")
        .output()
        .unwrap();
    assert!(!invalid.status.success());
    assert!(invalid.stdout.is_empty());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("underflow"));
    fs::remove_dir_all(dir).unwrap();
}
