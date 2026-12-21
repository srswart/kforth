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
            .env("CARGO_HOME", dir.join("empty cargo home"))
            .env("CARGO_NET_OFFLINE", "true")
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
        include_str!("../examples/tasks.kf"),
        include_str!("fixtures/task-failure.kf"),
        include_str!("fixtures/direct-channels.kf"),
        include_str!("fixtures/channel-work.kf"),
        include_str!("fixtures/direct-tasks.kf"),
        include_str!("fixtures/task-work.kf"),
        include_str!("../examples/format.kf"),
        include_str!("fixtures/output.kf"),
        include_str!("fixtures/output-trap.kf"),
        include_str!("../examples/storage.kf"),
        include_str!("fixtures/cells.kf"),
        include_str!("fixtures/buffer.kf"),
        include_str!("fixtures/tokens.kf"),
        include_str!("fixtures/retained.kf"),
        include_str!("fixtures/direct-storage.kf"),
        include_str!("../examples/records.kf"),
        include_str!("../examples/generics.kf"),
        include_str!("fixtures/direct-records.kf"),
        include_str!("../examples/checksum.kf"),
        include_str!("../examples/image.kf"),
        include_str!("../examples/stack.kf"),
        include_str!("fixtures/branch.kf"),
        include_str!("fixtures/loops.kf"),
        include_str!("fixtures/image-bounds.kf"),
        include_str!("fixtures/direct-bindings.kf"),
        include_str!("fixtures/binding-work.kf"),
        include_str!("../examples/text.kf"),
        include_str!("fixtures/owned.kf"),
        include_str!("fixtures/borrowed.kf"),
        include_str!("fixtures/direct-strings.kf"),
        include_str!("fixtures/text-work.kf"),
        include_str!("fixtures/storage-work.kf"),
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
        (
            "export : __kf_output_len ( -- ) cr ;",
            "reserved WebAssembly",
        ),
        (": private ( -- ) cr ;", "at least one exported word"),
        ("export : broken ( -- i32 ) 1 + ;", "stack underflow"),
        (
            include_str!("fixtures/syntax-error.kf"),
            "unexpected delimiter",
        ),
        (include_str!("fixtures/bad-record.kf"), "owned Note"),
        (include_str!("fixtures/bad-generic.kf"), "owned String"),
        (
            "record: Label ( text String ) ; generic: twice ( T -- T ) dup drop ;
             : bad ( Label -- Label ) twice ;",
            "owned Label",
        ),
        (
            "record: Label ( text String ) ; : bad ( Label -- String ) & Label.text nip ;",
            "copyable field",
        ),
        (
            "module: A pub record: Tag ( n i32 ) ; ;module
             module: B pub record: Tag ( n i32 ) ; ;module
             use: A use: B export : bad ( -- i32 ) 1 A::Tag B::Tag.n ;",
            "expected B::Tag, found A::Tag",
        ),
        (
            "record: P ( x i32 ) ; export : leak ( -- P ) 1 P ;",
            "export",
        ),
        (include_str!("fixtures/bad-crc.kf"), "&String"),
        (
            include_str!("fixtures/image-loan-error.kf"),
            "borrowed Image",
        ),
        ("export : bad ( -- ) sample dup 2drop ;", "owned Image"),
        (
            r#"export : bad ( -- i32 ) "abc" string & crc32c nip ;"#,
            "unknown",
        ),
        (
            "export : bad ( -- i32 ) sample & 0 0 green nip ;",
            "unknown",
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
            ": square ( i32 -- i32 ) dup * ;
             export : bad ( -- i32 ) 2 ' square spawn dup join swap join + ;",
            "copy",
        ),
        (
            "3 variable state : hidden ( -- i32 ) state @ ;
             : read-state ( i32 -- i32 ) hidden + ;
             : clean ( i32 -- i32 ) 1+ ;
             export : bad ( i32 -- i32 )
               5 swap if ' clean else ' read-state then spawn join ;",
            "hidden",
        ),
        (
            ": echo ( String -- String ) ;
             export : bad ( -- i32 ) \"hi\" string & swap ' echo spawn join nip & len nip ;",
            "borrowed String",
        ),
        ("export : bad ( -- ) 1 channel dup ;", "copy"),
        ("export : bad ( -- ) 1 channel 2 send drop ;", "drop"),
        (
            r#"export : bad ( -- ) 1 channel "x" string send ;"#,
            "expected i32",
        ),
        (
            r#"export : bad ( -- ) "a" string & swap channel ;"#,
            "borrowed",
        ),
        (
            ": worker ( i32 -- i32 ) channel close recv swap close ;
          export : bad ( -- i32 ) 1 ' worker spawn join ;",
            "worker",
        ),
        ("export : raw ( -- ) 42 0 ! ;", "Cell"),
        ("export : leak ( -- Buffer ) 1 buffer ;", "export"),
        (
            "export : bad ( -- ) 1 buffer dup drop drop ;",
            "owned Buffer",
        ),
        (
            "2 buffer: x export : bad ( -- ) x take-buffer & >r x ! r> drop ;",
            "borrowed Buffer",
        ),
        ("1048577 buffer: x export : bad ( -- ) ;", "buffer length"),
        (include_str!("fixtures/bad-join.kf"), "different live loans"),
        (include_str!("fixtures/duplicate-owner.kf"), "owned String"),
        (r#"export : leak ( -- String ) "x" string ;"#, "export"),
        (
            include_str!("fixtures/bad-loop.kf"),
            "return stack height mismatch",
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

fn call_graph(bytes: &[u8]) -> (Vec<(&str, u32)>, Vec<Vec<u32>>) {
    let mut exports = vec![];
    let mut callees = vec![];
    for section in Parser::new(0).parse_all(bytes) {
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
    (exports, callees)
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
    let (exports, callees) = call_graph(&bytes);
    // Compile-only entries occupy no functions. Of the three private words,
    // decoy is unquoted, sink has no result and bump is quoted twice.
    assert_eq!(exports, [("route", 4)]);
    assert_eq!(callees, [vec![], vec![], vec![], vec![2], vec![3]]);
}

#[test]
fn only_runtime_output_adds_memory_and_getters() {
    for (prefix, output) in [
        ("define: unused ( i32 -- i32 ) param emit ;", false),
        (": private ( -- ) cr ;", true),
        (
            "define: say ( i32 -- i32 ) param emit ; 65 make say hello",
            true,
        ),
        (": skipped ( -- ) 0 IF 7 . THEN ;", true),
    ] {
        let source = format!("{prefix} export : quiet ( -- i32 ) 9 ;");
        let module = kforth::check(&source).unwrap();
        let bytes = kforth::backend::emit_wasm(&module).unwrap();
        let mut names = vec![];
        let mut memories = 0;
        for section in Parser::new(0).parse_all(&bytes) {
            match section.unwrap() {
                Payload::MemorySection(entries) => memories += entries.count(),
                Payload::ExportSection(entries) => {
                    names.extend(entries.into_iter().map(|e| e.unwrap().name));
                }
                _ => {}
            }
        }
        let mut expected = vec!["quiet"];
        if output {
            expected.extend(["memory", "__kf_output_ptr", "__kf_output_len"]);
        }
        names.sort_unstable();
        expected.sort_unstable();
        assert_eq!(names, expected);
        assert_eq!(memories, u32::from(output));
    }
}

#[test]
fn specialization_reuse_respects_qualified_record_identity() {
    let source = "
        module: A pub record: Tag ( x i32 y i32 ) ; ;module
        module: B pub record: Tag ( x i32 y i32 ) ; ;module
        use: A use: B
        generic: keep ( T -- T ) ;
        export : read-tags ( -- i32 )
            1 2 A::Tag keep keep A::Tag.x
            3 4 B::Tag keep B::Tag.y + ;";
    let module = kforth::check(source).unwrap();
    let bytes = kforth::backend::emit_wasm(&module).unwrap();
    let (exports, bodies) = call_graph(&bytes);
    assert_eq!(exports.len(), 1);
    let calls = &bodies[exports[0].1 as usize];
    // Two constructors, one export and exactly two concrete keep bodies.
    assert_eq!(bodies.len(), 5);
    assert_eq!(calls.len(), 5);
    assert_eq!(calls[1], calls[2]);
    assert_ne!(calls[1], calls[4]);
    assert!(
        !Parser::new(0)
            .parse_all(&bytes)
            .any(|p| matches!(p.unwrap(), Payload::MemorySection(_)))
    );
}

#[test]
fn direct_bindings_are_selected_by_emitted_operations() {
    fn build(source: &str) -> Vec<u8> {
        let module = kforth::check(source).unwrap();
        let bytes = kforth::backend::emit_wasm(&module).unwrap();
        assert!(
            !Parser::new(0)
                .parse_all(&bytes)
                .any(|p| matches!(p.unwrap(), Payload::ImportSection(_)))
        );
        bytes
    }
    let integer = "export : probe ( -- i32 ) 1 invert ;";
    let template = r#"define: helper ( -- i32 ) param drop "abc" string & crc32 nip ;"#;
    assert_eq!(
        build(integer),
        build(&format!(
            "{template} define: photo ( -- i32 ) param drop sample & width nip ; {integer}"
        ))
    );
    let passive = build("record: Picture ( data Image ) ; export : probe ( -- i32 ) 1 ;");
    assert!(
        !Parser::new(0)
            .parse_all(&passive)
            .any(|p| matches!(p.unwrap(), Payload::MemorySection(_)))
    );
    let count = |source: &str| call_graph(&build(source)).1.len();
    let text = count(r#"export : probe ( -- i32 ) "abc" string & len nip ;"#);
    let checksum = count(r#"export : probe ( -- i32 ) "abc" string & crc32 drop & crc32 nip ;"#);
    assert_eq!(checksum, text + 1);
    let generated = format!(
        "{template} 0 make helper private-hash export : probe ( -- i32 ) ' private-hash execute ;"
    );
    assert_eq!(count(&generated), checksum + 1);
    let sample = count("export : probe ( -- ) sample drop ;");
    assert_eq!(
        count("export : probe ( -- ) sample grayscale grayscale drop ;"),
        sample + 1
    );
    assert_eq!(
        count("export : probe ( -- ) sample &mut invert drop ;"),
        sample + 1
    );
}

#[test]
fn scoped_integer_workers_need_no_host_or_heap() {
    let source = include_str!("fixtures/direct-tasks.kf");
    let example = include_str!("../examples/tasks.kf")
        .split("export : ordered")
        .next()
        .unwrap();
    assert!(source.starts_with(example));
    let module = kforth::check(example).unwrap();
    let bytes = kforth::backend::emit_wasm(&module).unwrap();
    for section in Parser::new(0).parse_all(&bytes) {
        match section.unwrap() {
            Payload::ImportSection(_) | Payload::MemorySection(_) => {
                panic!("unexpected host or memory")
            }
            Payload::ExportSection(entries) => {
                let names: Vec<_> = entries.into_iter().map(|e| e.unwrap().name).collect();
                assert_eq!(names, ["total", "difference"]);
            }
            _ => {}
        }
    }
}

#[test]
fn channels_are_linked_only_in_emitted_bodies() {
    let uses_memory = |src| {
        let module = kforth::check(src).unwrap();
        let bytes = kforth::backend::emit_wasm(&module).unwrap();
        Parser::new(0)
            .parse_all(&bytes)
            .any(|p| matches!(p.unwrap(), Payload::MemorySection(_)))
    };
    assert!(!uses_memory(
        "define: pipe ( -- ) param channel close close ;
        export : plain ( -- i32 ) 2 ;"
    ));
    for source in [
        "define: print-one ( i32 -- i32 ) param drop 1 channel close close ;
             65 make print-one unused export : ok ( -- i32 ) 2 ;",
        "export : dead ( -- i32 ) 0 IF 1 channel close close 1 ELSE 42 THEN ;",
        ": private ( -- ) 1 channel close close ; export : ok ( -- i32 ) 2 ;",
    ] {
        assert!(uses_memory(source));
    }
}

#[test]
fn read_only_exports_cost_constant_fuel_after_success_and_rollback() {
    use wasmi::{Config, Engine, Linker, Module, Store};
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let mut measurements = vec![];
    for size in [0, 64, 4096, 65536] {
        let source = format!(
            "{size} buffer: unused 0 variable v
            : read-v ( -- i32 ) v @ ;
            export : status ( -- i32 ) read-v ;
            export : plain ( -- i32 ) 200 ;
            export : write ( i32 -- ) v ! ;
            export : fail ( -- i32 ) 99 write 1 0 / ;"
        );
        let bytes = kforth::backend::emit_wasm(&kforth::check(&source).unwrap()).unwrap();
        let module = Module::new(&engine, &bytes[..]).unwrap();
        let mut store = Store::new(&engine, ());
        store.set_fuel(10_000_000).unwrap();
        let instance = Linker::new(&engine)
            .instantiate(&mut store, &module)
            .unwrap()
            .ensure_no_start(&mut store)
            .unwrap();
        instance
            .get_typed_func::<i32, ()>(&store, "write")
            .unwrap()
            .call(&mut store, 37)
            .unwrap();
        assert!(
            instance
                .get_typed_func::<(), i32>(&store, "fail")
                .unwrap()
                .call(&mut store, ())
                .is_err()
        );
        let mut costs = vec![];
        for (name, expected) in [("plain", 200), ("status", 37)] {
            store.set_fuel(1000).unwrap();
            assert_eq!(
                instance
                    .get_typed_func::<(), i32>(&store, name)
                    .unwrap()
                    .call(&mut store, ())
                    .unwrap(),
                expected
            );
            costs.push(1000 - store.get_fuel().unwrap());
        }
        measurements.push(costs);
    }
    assert!(
        measurements.windows(2).all(|pair| pair[0] == pair[1]),
        "{measurements:?}"
    );
}
