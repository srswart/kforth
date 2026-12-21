use std::process::{Command, Output};

const MATH: &str = "examples/math.kf";

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kforth"))
        .args(args)
        .env_remove("CARGO")
        .env_remove("RUSTC")
        .env("PATH", "")
        .output()
        .unwrap()
}

fn fails(args: &[&str], expected: &str) {
    let result = run(args);
    assert!(!result.status.success(), "{args:?} unexpectedly succeeded");
    assert!(result.stdout.is_empty(), "{result:?}");
    let error = String::from_utf8(result.stderr).unwrap();
    assert!(
        error.contains(expected),
        "{args:?}: {error:?} lacks {expected:?}"
    );
}

#[test]
fn version_matches_the_installed_package_without_cargo() {
    for option in ["-V", "--version"] {
        let result = run(&[option]);
        assert!(result.status.success());
        assert!(result.stderr.is_empty());
        assert_eq!(
            result.stdout,
            concat!("kforth ", env!("CARGO_PKG_VERSION"), "\n").as_bytes()
        );
    }
    fails(&["--version", "extra"], "Usage");
}

#[test]
fn help_lists_commands_and_targets() {
    let result = run(&["--help"]);
    assert!(result.status.success());
    assert!(result.stderr.is_empty());
    let help = String::from_utf8(result.stdout).unwrap();
    for word in ["check", "build", "native", "wasm", "wasi", "wasm-direct"] {
        assert!(help.contains(word), "missing {word}");
    }
}

#[test]
fn invalid_commands_fail_before_reading_inputs() {
    for args in [
        &[][..],
        &["check"],
        &["run", MATH],
        &["check", MATH, "more.kf"],
        &["check", MATH, "--target", "native"],
        &["build", MATH, "--target"],
        &["build", MATH, "--target", "other"],
        &["build", MATH, "--target", "wasm", "--target", "wasi"],
        &["check", "--unknown"],
    ] {
        fails(args, "Usage");
    }
    fails(&["check", "missing.kf"], "missing.kf");
}

#[test]
fn build_never_claims_a_missing_artifact() {
    fails(&["build", MATH], "could not start Cargo for native");
    for target in ["native", "wasm", "wasi"] {
        fails(
            &["build", MATH, "--target", target],
            &format!("could not start Cargo for {target}"),
        );
    }
}

#[test]
fn checks_math_without_a_toolchain() {
    let result = run(&["check", MATH]);
    assert!(result.status.success(), "{result:?}");
    assert!(result.stderr.is_empty());
    assert!(String::from_utf8_lossy(&result.stdout).contains("3 words"));
}

#[test]
fn reports_semantic_errors_before_target_selection_reaches_codegen() {
    for command in ["check", "build"] {
        fails(
            &[command, "tests/fixtures/underflow.kf"],
            "tests/fixtures/underflow.kf:2:9: error at `*`: stack underflow",
        );
        fails(&[command, "tests/fixtures/duplicate-owner.kf"], "clone");
    }
}

#[test]
fn syntax_errors_include_unicode_column_and_token() {
    fails(
        &["check", "tests/fixtures/syntax-error.kf"],
        "tests/fixtures/syntax-error.kf:2:12: error at `)`",
    );
    fails(
        &[
            "build",
            "tests/fixtures/syntax-error.kf",
            "--target",
            "wasm",
        ],
        "unexpected delimiter",
    );
}

#[test]
fn borrowing_errors_name_both_sites_without_cargo() {
    let file = "tests/fixtures/loan-error.kf";
    for command in ["check", "build"] {
        fails(&[command, file], "loan-error.kf:4:5: error");
        fails(&[command, file], "loan-error.kf:2:16: note: shared borrow");
    }
    let valid = run(&["check", "examples/text.kf"]);
    assert!(valid.status.success(), "{valid:?}");
}

#[test]
fn rejects_invalid_contract_examples_before_invoking_cargo() {
    let path = format!("target/bad-effect-{}.kf", std::process::id());
    std::fs::create_dir_all("target").unwrap();
    for (definition, error) in [
        (r#": w ( -- i32 ) 1 + ;"#, "underflow"),
        (r#": w ( -- i32 ) 1 "x" + ;"#, "expected i32, found str"),
        (
            r#": bad ( i32 -- i32 ) dup ;"#,
            "expected 1 value at return, found 2",
        ),
        (r#": w ( -- ) "a" string dup ;"#, "cannot dup"),
        (
            r#": w ( -- ) "a" string & swap drop ;"#,
            "shared borrow starts here",
        ),
        (
            r#": w ( -- ) "a" string & swap &mut ;"#,
            "shared borrow starts here",
        ),
        (
            r#": w ( -- ) "a" string &mut swap & ;"#,
            "exclusive borrow starts here",
        ),
        (
            r#": w ( -- ) "a" string & swap & drop drop ;"#,
            "shared borrow starts here",
        ),
    ] {
        std::fs::write(&path, definition).unwrap();
        fails(&["build", &path], error);
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn image_build_diagnoses_the_surviving_loan_before_cargo() {
    let file = "tests/fixtures/image-loan-error.kf";
    fails(
        &["build", file],
        "3:5: error at `drop`: cannot drop a borrowed Image",
    );
    fails(&["build", file], "2:12: note: shared borrow");
}

#[test]
fn conditional_loan_errors_precede_cargo_on_every_target() {
    for target in ["native", "wasi", "wasm", "wasm-direct"] {
        fails(
            &["build", "tests/fixtures/bad-join.kf", "--target", target],
            "error at `THEN`: IF arms leave different live loans",
        );
    }
}

#[test]
fn library_collision_points_at_the_user_name_before_codegen() {
    for command in ["check", "build"] {
        fails(
            &[command, "tests/fixtures/bad-library.kf"],
            "tests/fixtures/bad-library.kf:2:5: error at `SPaCes`: standard library word",
        );
    }
}

#[test]
fn qualified_calls_and_private_targets_reach_the_cli() {
    assert!(run(&["check", "examples/modules.kf"]).status.success());
    for cmd in ["check", "build"] {
        fails(
            &[cmd, "tests/fixtures/bad-private.kf"],
            "5:21: error at `Box::hidden`: private",
        );
    }
}

#[test]
fn cli_requires_explicit_libraries_in_any_order() {
    let root = "examples/library/combined.kf";
    let base = "examples/library/base.kf";
    let double = "examples/library/double.kf";
    let triple = "examples/library/triple.kf";
    fails(&["check", root], "root -> Double");
    fails(&["check", root, "--lib", double], "Double -> Base");
    fails(
        &["build", root, "--lib", base, "--lib", base],
        "duplicate module",
    );
    fails(&["check", root, "--lib"], "Usage");
    fails(&["check", root, "--lib", MATH], "module:");
    let ok = run(&[
        "check", root, "--lib", triple, "--lib", double, "--lib", base,
    ]);
    assert!(ok.status.success(), "{ok:?}");
}

#[test]
fn numeric_is_an_explicit_bundled_module() {
    let root = "examples/clamp.kf";
    let ok = run(&["check", root, "--stdlib", "nUmErIc"]);
    assert!(ok.status.success(), "{ok:?}");
    fails(&["check", root], "root -> Numeric");
    fails(&["check", MATH, "--stdlib"], "Usage");
    fails(
        &["check", MATH, "--stdlib", "other"],
        "unknown standard module",
    );
    fails(
        &[
            "check",
            root,
            "--stdlib",
            "numeric",
            "--lib",
            "stdlib/numeric.kf",
        ],
        "duplicate module",
    );
    let mixed = run(&[
        "check",
        root,
        "--lib",
        "examples/library/base.kf",
        "--stdlib",
        "numeric",
    ]);
    assert!(mixed.status.success(), "{mixed:?}");
}

#[test]
fn test_command_checks_without_cargo_and_never_confuses_missing_tools_with_traps() {
    let dir = std::env::temp_dir().join(format!("kforth test cli {}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("suite.kf");
    let path = file.to_str().unwrap();
    std::fs::write(&file, "test: pair T{ 1 0 / -> trap }T T{ 1 2 -> 1 2 }T ;").unwrap();
    let pass = run(&["test", path]);
    assert!(pass.status.success(), "{pass:?}");
    assert_eq!(pass.stdout, b"2 passed, 0 failed\n");
    fails(&["test", path, "--target", "other"], "Invalid test target");
    fails(
        &["test", path, "--target", "wasm-direct"],
        "could not start node",
    );
    fails(
        &["test", path, "--target", "native"],
        "could not start Cargo",
    );
    fails(&["test", MATH], "no tests found");
    std::fs::write(&file, "test: pair\n  T{ 1 2 -> 2 1 }T T{ 7 -> 7 }T ;").unwrap();
    fails(&["test", path], "suite.kf:2:3:");
    fails(&["test", path], "expected [2, 1], actual [1, 2]");
    fails(&["test", path], "1 passed, 1 failed");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn contract_flags_and_seed_replay() {
    let path = "examples/contracts.kf";
    for args in [
        vec!["test", path, "--contracts=off"],
        vec!["test", path, "--seed", "-1"],
        vec!["test", path, "--seed", "2", "--seed", "2"],
        vec!["build", path, "--contracts=off", "--contracts=trap"],
        vec!["build", path, "--contracts=bogus"],
        vec!["build", path, "--seed", "1"],
    ] {
        fails(&args, "Usage");
    }
    let a = run(&["test", path, "--seed", "18446744073709551615"]);
    assert!(a.status.success(), "{a:?}");
    let text = String::from_utf8(a.stdout).unwrap();
    assert!(text.contains("--seed 18446744073709551615: 256 attempted"));
    assert!(text.ends_with("3 passed, 0 failed\n"));
}

#[test]
fn each_command_has_scoped_help() {
    let cli = env!("CARGO_BIN_EXE_kforth");
    for topic in [
        "project",
        "project init",
        "project add",
        "project lock",
        "project update",
        "project inspect",
        "project bundle",
        "model",
        "model inspect",
        "solve",
        "check",
        "build",
        "test",
        "repl",
        "lsp",
        "dap",
    ] {
        let args: Vec<_> = topic.split_whitespace().collect();
        let result = Command::new(cli)
            .args(&args)
            .arg("--help")
            .output()
            .unwrap();
        let alias = Command::new(cli).arg("help").args(&args).output().unwrap();
        assert!(result.status.success() && alias.status.success(), "{topic}");
        assert_eq!(result.stdout, alias.stdout);
        let help = String::from_utf8(result.stdout).unwrap();
        assert!(
            help.contains(topic) && !help.contains("kforth --version"),
            "{topic}"
        );
    }
}
