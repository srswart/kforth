use std::{fs, path::PathBuf, process::Command};

#[test]
fn direct_build_uses_the_checker_and_never_needs_cargo() {
    let dir = std::env::current_dir()
        .unwrap()
        .join(format!("target/direct test {}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let run = |source: &str| {
        fs::write(dir.join("input.kf"), source).unwrap();
        Command::new(env!("CARGO_BIN_EXE_kforth"))
            .current_dir(&dir)
            .env("PATH", "")
            .env_remove("CARGO")
            .args(["build", "input.kf", "--target", "wasm-direct"])
            .output()
            .unwrap()
    };
    let mut previous = None;
    for source in [
        include_str!("../examples/math.kf"),
        include_str!("../examples/numbers.kf"),
        include_str!("fixtures/direct.kf"),
        include_str!("../examples/guard.kf"),
        include_str!("fixtures/branch-trap.kf"),
        include_str!("fixtures/direct-branches.kf"),
        include_str!("../examples/loops.kf"),
        include_str!("fixtures/direct-loops.kf"),
        include_str!("fixtures/direct-depth.kf"),
    ] {
        let result = run(source);
        assert!(result.status.success(), "{result:?}");
        let path = PathBuf::from(String::from_utf8(result.stdout).unwrap().trim());
        assert!(path.starts_with(dir.join("target/kforth")));
        assert!(path.ends_with("wasm-direct/program.wasm"));
        let bytes = fs::read(path).unwrap();
        assert!(bytes.starts_with(b"\0asm\x01\0\0\0"));
        assert_ne!(previous.as_ref(), Some(&bytes));
        previous = Some(bytes);
    }
    for (source, reason) in [
        (": main ( -- i32 ) 1 ;", "at least one exported word"),
        ("export : memory ( -- i32 ) 1 ;", "reserved WebAssembly"),
        ("export : broken ( -- i32 ) 1 + ;", "stack underflow"),
        (
            include_str!("fixtures/syntax-error.kf"),
            "unexpected delimiter",
        ),
        (include_str!("fixtures/loan-error.kf"), "shared borrow"),
        (include_str!("fixtures/bad-join.kf"), "different live loans"),
        (
            "export : dead ( -- i32 ) 0 IF 65 emit 1 ELSE 42 THEN ;",
            "unsupported",
        ),
        (include_str!("../examples/text.kf"), "unsupported"),
        (
            include_str!("fixtures/bad-loop.kf"),
            "return stack height mismatch",
        ),
        (
            ": private ( -- ) 65 emit ; export : ok ( -- i32 ) 2 ;",
            "unsupported",
        ),
    ] {
        let result = run(source);
        assert!(
            !result.status.success() && result.stdout.is_empty(),
            "{source}"
        );
        let message = String::from_utf8(result.stderr).unwrap();
        assert!(message.contains(reason), "{source}: {message}");
    }
    fs::remove_dir_all(dir).unwrap();
}
