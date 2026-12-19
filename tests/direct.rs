use std::{fs, path::PathBuf, process::Command};
use wasmparser::{Operator, Parser, Payload};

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
        include_str!("../examples/dispatch.kf"),
        include_str!("../examples/metaprogramming.kf"),
        include_str!("../examples/modules.kf"),
        include_str!("fixtures/direct-link.kf"),
        include_str!("fixtures/direct-tokens.kf"),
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
        (
            include_str!("fixtures/bad-token.kf"),
            "requires an execution token",
        ),
        (include_str!("fixtures/bad-private.kf"), "private word"),
        (
            ": keep ( i32 -- i32 ) ; : discard ( i32 -- ) drop ;
             export : bad ( i32 -- i32 ) 1 IF ' keep ELSE ' discard THEN execute ;",
            "execution token effects differ",
        ),
        (
            "define: print-one ( i32 -- i32 ) param emit ;
             65 make print-one unused export : ok ( -- i32 ) 2 ;",
            "unsupported",
        ),
        ("0 variable x export : ok ( -- i32 ) 2 ;", "unsupported"),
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

#[test]
fn dispatch_only_calls_matching_quotations_in_its_own_body() {
    let source = "
        define: unused ( i32 -- i32 ) param + ;
        compiler: double! ( i32 -- i32 ) postpone dup postpone + ;
        generic: identity ( T -- T ) ;
        : decoy ( i32 -- i32 ) 99 + ;
        : sink ( i32 -- ) drop ;
        : bump ( i32 -- i32 ) 1+ ;
        export : route ( i32 -- i32 )
            ' sink drop ' bump drop ' bump execute ;";
    let module = kforth::check(source).unwrap();
    let bytes = kforth::backend::emit_wasm(&module).unwrap();
    let mut exports = vec![];
    let mut callees = vec![];
    for section in Parser::new(0).parse_all(&bytes) {
        match section.unwrap() {
            Payload::ExportSection(entries) => {
                for entry in entries {
                    let export = entry.unwrap();
                    exports.push((export.name, export.index));
                }
            }
            Payload::CodeSectionEntry(body) => {
                let mut calls = vec![];
                for op in body.get_operators_reader().unwrap() {
                    if let Operator::Call { function_index } = op.unwrap() {
                        calls.push(function_index);
                    }
                }
                callees.push(calls);
            }
            _ => {}
        }
    }
    // Compile-only entries occupy no functions. Of the three private words,
    // decoy is unquoted, sink has no result and bump is quoted twice.
    assert_eq!(exports, [("route", 4)]);
    assert_eq!(callees, [vec![], vec![], vec![], vec![2], vec![3]]);
}
