use super::*;
use crate::check;

fn generate(source: &str, target: Target) -> Package {
    emit(&check(source).unwrap(), target).unwrap()
}

#[test]
fn commands_share_word_bodies_and_print_the_entry_result() {
    let math = include_str!("../../examples/math.kf");
    let native = generate(math, Target::Native);
    let wasi = generate(math, Target::Wasi);
    assert_eq!(native.source, wasi.source);
    assert!(native.manifest.contains("[[bin]]"));
    assert!(native.source.contains("println!(\"{}\", word_2());"));
    assert!(!native.source.contains("export_name"));
    let wasm = generate(math, Target::Wasm);
    assert!(wasm.manifest.contains("cdylib"));
    assert!(wasm.source.contains("export_name = \"square\""));
    assert!(wasm.source.contains("export_name = \"calculate\""));
    assert!(!wasm.source.contains("fn main("));
    assert_eq!(wasm.source.matches("export_name").count(), 2);
}

#[test]
fn arithmetic_wraps_and_stack_shuffles_only_change_operands() {
    let p = generate(
        ": main ( -- i32 ) 2147483647 1 + -1 swap * ;",
        Target::Native,
    );
    assert!(p.source.contains("v0.wrapping_add(v1)"));
    assert!(p.source.contains("v3.wrapping_mul(v2)"));
    assert!(p.source.contains("let v4: i32"));
}

#[test]
fn rust_keywords_and_private_names_cannot_change_the_export_table() {
    let p = generate(
        ": fn ( i32 -- ) drop ; export : match ( i32 -- ) fn ;",
        Target::Wasm,
    );
    assert!(p.source.contains("export_name = \"match\""));
    assert!(!p.source.contains("export_name = \"fn\""));
    assert!(p.source.contains("word_0(v0);"));
}

#[test]
fn requires_an_entry_for_each_host() {
    let module = check(": private ( -- ) ;").unwrap();
    for target in [Target::Native, Target::Wasi] {
        assert!(emit(&module, target).unwrap_err().contains("main"));
    }
    assert!(emit(&module, Target::Wasm).unwrap_err().contains("export"));
}

#[test]
fn rejects_reserved_wasm_exports_before_linking() {
    for name in ["memory", "__heap_base", "__data_end", "_start", "memcpy"] {
        let source = format!("export : {name} ( -- ) ;");
        let err = emit(&check(&source).unwrap(), Target::Wasm).unwrap_err();
        assert!(err.contains(name), "{err}");
    }
}

#[test]
fn selects_the_correct_rust_target() {
    assert_eq!(Target::Native.rust_target(), None);
    assert_eq!(Target::Wasm.rust_target(), Some("wasm32-unknown-unknown"));
    assert_eq!(Target::Wasi.rust_target(), Some("wasm32-wasip1"));
}

#[test]
fn text_uses_safe_references_and_checked_byte_lengths() {
    let p = generate(include_str!("../../examples/text.kf"), Target::Native);
    assert!(p.source.contains("&mut String = &mut v"));
    assert!(p.source.contains("&String = &v"));
    assert!(p.source.contains("i32::try_from("));
    assert!(p.source.contains(".len()"));
    assert_eq!(p.source.matches("drop(").count(), 1);
    assert!(!p.source.contains(".clone()"));
    assert!(!p.source.contains("unsafe"));
}

#[test]
fn image_module_is_private_and_only_explicit_clones_copy_pixels() {
    let math = generate(include_str!("../../examples/math.kf"), Target::Native);
    assert!(!math.source.contains("mod image"));
    let probe = include_str!("../../examples/image.kf");
    for target in [Target::Native, Target::Wasi, Target::Wasm] {
        let package = generate(probe, target);
        assert_eq!(package.source.matches("mod image {").count(), 1);
        assert!(!package.manifest.contains("dependencies"));
        assert!(!package.source.contains(env!("CARGO_MANIFEST_DIR")));
        assert!(!package.source.contains(".clone()"));
        assert!(package.source.contains("&mut image::Image = &mut v"));
        assert!(package.source.contains("&image::Image = &v"));
        assert!(package.source.contains("drop(v"));
        assert!(package.source.contains("pixel coordinates out of bounds"));
    }
    let copy = generate(
        ": main ( -- i32 ) sample clone & width swap drop swap & height swap drop + ;",
        Target::Native,
    );
    assert_eq!(copy.source.matches(".clone()").count(), 1);
    assert!(copy.source.contains(".width()") && copy.source.contains(".height()"));
}

#[test]
fn mixed_case_main_and_punctuation_reach_the_correct_hosts() {
    let src = "EXPORT : 2-Times? ( i32 -- i32 ) DUP + ; : Main ( -- i32 ) 3 2-times? ;";
    assert!(
        generate(src, Target::Wasm)
            .source
            .contains("export_name = \"2-Times?\"")
    );
    assert!(generate(src, Target::Native).source.contains("word_1()"));
}

#[test]
fn stack_destruction_and_depth_stay_internal() {
    let src = ": level ( -- i32 ) depth ; export : count ( i32 -- i32 ) sample & 2drop level nip ; : main ( -- i32 ) 9 count ;";
    let lib = generate(src, Target::Wasm);
    assert!(lib.source.contains("fn export_1(v0: i32) -> i32"));
    assert_eq!(lib.source.matches("drop(v").count(), 1);
    assert!(!lib.source.contains(".clone()"));
    assert!(generate(src, Target::Native).source.contains("fn main()"));
}

#[test]
fn numeric_invert_and_masks_need_no_image_bindings() {
    let p = generate(
        "export : choose ( i32 i32 -- i32 ) < invert 42 and ;",
        Target::Wasm,
    );
    assert!(!p.source.contains("mod image"));
    assert!(p.source.contains("export_name = \"choose\""));
}

#[test]
fn branch_results_pass_owners_and_depth_without_cloning() {
    let source = include_str!("../../tests/fixtures/branch.kf");
    for target in [Target::Native, Target::Wasi, Target::Wasm] {
        let rust = generate(source, target).source;
        assert!(rust.contains("if v0 != 0"));
        assert!(rust.contains("} else {"));
        assert!(rust.contains("word_2(base + 0)"));
        assert!(rust.contains("fn divide("));
        assert!(!rust.contains(".clone()"));
    }
    let empty = generate(": main ( -- i32 ) 1 IF ELSE THEN 9 ;", Target::Native);
    assert!(!empty.source.contains("fn divide("));
    assert!(!empty.source.contains("mod image"));
}

#[test]
fn return_stack_uses_existing_locals_and_only_copies_eligible_values() {
    let rust = generate(
        ": main ( -- i32 ) sample >r r> & width nip >r r@ r> + ;",
        Target::Native,
    )
    .source;
    assert!(rust.contains("let v3: i32 = v2;"));
    assert!(!rust.contains(".clone()"));
}

#[test]
fn loops_lower_to_iterative_rust_with_parallel_owner_transfers() {
    let source = include_str!("../../tests/fixtures/loops.kf");
    for target in [Target::Native, Target::Wasm, Target::Wasi] {
        let rust = generate(source, target).source;
        assert!(rust.contains("loop {") && rust.contains("break"));
        assert!(!rust.contains(".clone()"));
    }
}

#[test]
fn output_is_optional_and_integer_exports_keep_their_signatures() {
    let src = include_str!("../../tests/fixtures/output.kf");
    let wasm = generate(src, Target::Wasm).source;
    assert!(wasm.contains("pub extern \"C\" fn export_1() -> i32"));
    for getter in ["__kf_output_ptr", "__kf_output_len"] {
        assert!(wasm.contains(getter));
        assert!(!generate(src, Target::Wasi).source.contains(getter));
        assert!(
            !generate(include_str!("../../examples/math.kf"), Target::Wasm)
                .source
                .contains(getter)
        );
    }
    assert_eq!(
        generate(src, Target::Native).source,
        generate(src, Target::Wasi).source
    );
    let err = emit(
        &check("export : __kf_output_ptr ( -- i32 ) cr 7 ;").unwrap(),
        Target::Wasm,
    )
    .unwrap_err();
    assert!(err.contains("reserved WebAssembly export"));
}

#[test]
fn only_emitted_words_request_bindings() {
    let plain = generate(": main ( -- i32 ) 1 ;", Target::Native);
    assert!(!plain.manifest.contains("[dependencies]"));
    assert_eq!(plain.lockfile.matches("[[package]]").count(), 1);
    let template = "define: future ( -- i32 ) param drop sample & width nip ;";
    let unused = generate(&format!("{template} : main ( -- i32 ) 1 ;"), Target::Native);
    assert!(!unused.source.contains("mod image"));
    let quoted = generate(
        &format!("{template} 2 make future get-width : main ( -- i32 ) ' get-width execute ;"),
        Target::Native,
    );
    assert!(quoted.source.contains("mod image"));
    assert_eq!(quoted.lockfile, plain.lockfile);
}

#[test]
fn rust_test_package_is_private_and_needs_no_main() {
    let file = "test: pair T{ 1 0 / -> trap }T T{ 1 2 swap -> 2 1 }T ;";
    let module = check(file).unwrap();
    for target in [Target::Native, Target::Wasi, Target::Wasm] {
        let h = emit_tests(&module, target).unwrap();
        assert!(h.source.contains("tasks::charge_steps("));
        assert!(h.source.contains("vec![v1, v0]"));
        assert!(emit(&module, target).is_err());
    }
    let base = "export : sq ( i32 -- i32 ) dup * ; : main ( -- i32 ) 4 sq ;";
    let extra = format!("{base} {file}");
    for t in [Target::Native, Target::Wasi, Target::Wasm] {
        assert_eq!(generate(base, t).source, generate(&extra, t).source);
    }
}

#[test]
fn direct_test_exports_include_ordered_result_slots_only_in_harnesses() {
    let base = "export : twice ( i32 -- i32 ) 2 * ;";
    let src =
        format!("{base} test: pair T{{ 1 2 ' twice execute -> 1 4 }}T T{{ 1 0 / -> trap }}T ;");
    let module = check(&src).unwrap();
    let bytes = emit_wasm_tests(&module).unwrap();
    let names = wasmparser::Parser::new(0)
        .parse_all(&bytes)
        .find_map(|part| {
            if let wasmparser::Payload::ExportSection(exports) = part.unwrap() {
                Some(
                    exports
                        .into_iter()
                        .map(|e| e.unwrap().name)
                        .collect::<Vec<_>>(),
                )
            } else {
                None
            }
        })
        .unwrap();
    for name in [
        "__kf_test_0",
        "__kf_test_1",
        "__kf_test_2",
        "__kf_slot_0",
        "__kf_slot_1",
    ] {
        assert!(names.contains(&name), "{names:?}");
    }
    assert!(!names.contains(&"twice"));
    assert_eq!(
        emit_wasm(&module).unwrap(),
        emit_wasm(&check(base).unwrap()).unwrap()
    );
}

#[test]
fn rust_contracts_are_mandatory_for_probes_and_erased_for_release() {
    let m=check("export : f ( x i32 -- r i32 ) ensures{ r x <> } ; : main ( -- i32 ) 1 f ; test: t T{ 2 f -> trap }T ;").unwrap();
    let plain = check("export : f ( i32 -- i32 ) ; : main ( -- i32 ) 1 f ;").unwrap();
    for target in [Target::Native, Target::Wasi, Target::Wasm] {
        assert_eq!(
            emit(&m, target).unwrap().source,
            emit(&plain, target).unwrap().source
        );
        assert!(
            emit_tests(&m, target)
                .unwrap()
                .source
                .contains("postcondition failed")
        );
    }
}

#[test]
fn direct_contracts_leave_no_release_abi() {
    let m = check("export : f ( x i32 -- r i32 ) ensures{ r x <> } ; test: t T{ 2 f -> trap }T ;")
        .unwrap();
    let plain = check("export : f ( i32 -- i32 ) ;").unwrap();
    assert_eq!(emit_wasm(&m).unwrap(), emit_wasm(&plain).unwrap());
    assert!(
        emit_wasm_tests(&m)
            .unwrap()
            .windows(13)
            .any(|w| w == b"__kf_contract")
    );
}

#[test]
fn only_owned_wasm_exports_add_canonical_entry_points() {
    let plain = generate("export : cabi_realloc ( -- i32 ) 4 ;", Target::Wasm);
    assert!(!plain.source.contains("mod exchange"));
    let m = check("export : id ( String -- String ) ; : main ( -- i32 ) 0 ;").unwrap();
    assert!(emit_wasm(&m).is_ok());
    for target in [Target::Native, Target::Wasi] {
        assert!(emit(&m, target).unwrap_err().contains("--target wasm"));
    }
    for name in ["cabi_realloc", "cabi_post_id"] {
        let code = format!("export : id ( Buffer -- Buffer ) ; export : {name} ( -- ) ;");
        assert!(
            emit_wasm(&check(&code).unwrap())
                .unwrap_err()
                .contains("collision")
        );
        assert!(
            emit(&check(&code).unwrap(), Target::Wasm)
                .unwrap_err()
                .contains("collision")
        );
    }
    let wide = format!(
        "export : many ( {} -- ) {} ;",
        "Buffer ".repeat(9),
        "drop ".repeat(9)
    );
    assert!(
        emit_wasm(&check(&wide).unwrap())
            .unwrap_err()
            .contains("16 flat")
    );
    assert!(
        emit(&check(&wide).unwrap(), Target::Wasm)
            .unwrap_err()
            .contains("16 flat")
    );
}

#[test]
fn charge_groups_keep_fault_and_control_sites_separate() {
    let module = check(": main ( -- i32 ) 1 0 / 99 + ;").unwrap();
    let word = &module.compiled_words()[0];
    assert_eq!(super::charge_groups(word), [2, 0, 1, 2, 0]);
    let module = check(": main ( -- i32 ) 0 BEGIN 1+ dup 2 = UNTIL ;").unwrap();
    let word = &module.compiled_words()[0];
    assert_eq!(super::charge_groups(word), [1, 1, 4, 0, 0, 0, 1, 1]);
}
