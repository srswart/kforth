//! Execute the same widened division table through the compiled-test entry.
#![cfg(kf_direct_host)]
#[path = "../src/runtime/division.rs"]
mod oracle;
use std::{fmt::Write, fs, process::Command};

#[test]
fn compiled_quotients_match_the_runtime_table() {
    let target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-linux-direct",
        ("linux", "aarch64") => "arm64-linux-direct",
        ("macos", "aarch64") => "arm64-macos-direct",
        _ => unreachable!(),
    };
    let dir = std::env::temp_dir().join(format!("kforth-quotients-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("quotients.kf");
    // Variables keep the dividend unknown when checked probes are inlined.
    let mut source = String::from("0 variable a\n0 variable b\ntest: quotient-table\n");
    for divisor in [1, 2, 4, 2048, 4096, 1 << 30] {
        for (a, b) in [
            (-7, 3),
            (7, -3),
            (-7, -3),
            (0, 1),
            (i32::MIN, -1),
            (i32::MIN, i32::MIN),
            (i32::MAX, i32::MAX),
        ] {
            for (ops, q) in [
                (
                    format!("a @ {divisor} /"),
                    oracle::divide(a, 1, divisor).unwrap().1,
                ),
                (
                    format!("a @ b @ {divisor} */"),
                    oracle::divide(a, b, divisor).unwrap().1,
                ),
                (
                    format!("a @ dup {divisor} */"),
                    oracle::divide(a, a, divisor).unwrap().1,
                ),
            ] {
                writeln!(source, " T{{ {a} a ! {b} b ! {ops} -> {q} }}T").unwrap();
            }
        }
    }
    fs::write(&file, source + ";\n").unwrap();
    for level in ["--opt=0", "--opt=1"] {
        let result = Command::new(env!("CARGO_BIN_EXE_kforth"))
            .current_dir(&dir)
            .arg("test")
            .arg(&file)
            .args(["--target", target, level])
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
    }
    fs::remove_dir_all(dir).unwrap();
}
