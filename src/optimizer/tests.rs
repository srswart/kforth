use super::*;
use crate::backend::{CommandSteps, Contracts, NativeMachine, emit_native_optimized};
use crate::syntax::Type;

fn plan<'a>(words: &[Word<'a>], level: Level) -> Lowered<'a> {
    let id = words
        .iter()
        .position(|w| w.name == "choice-fixture" || w.name == "main")
        .unwrap();
    let mut remaining = MODULE_GROWTH;
    Lowered::new(
        words,
        id,
        level,
        words[id].output.as_slice(),
        &mut remaining,
    )
    .unwrap()
}

#[test]
fn corrupted_edges_values_owners_and_charges_fail_closed() {
    let module = crate::check(": choice-fixture ( i32 -- i32 ) IF 1 ELSE 2 THEN ;").unwrap();
    let before = plan(module.words(), Level::Zero);
    for change in 0..3 {
        let mut bad = before.clone();
        match change {
            0 => bad.word.instructions[0].op = Op::If { otherwise: 1 },
            1 => bad.word.instructions[0].inputs[0].id = 1, // true arm's later definition
            _ => bad.sites[1].weight += 1,
        }
        assert!(validate::scalar_pass(&before, &bad, &[]).is_err());
    }
    let module = crate::check(": choice-fixture ( Buffer Buffer -- ) drop drop ;").unwrap();
    let before = plan(module.words(), Level::Zero);
    let mut bad = before.clone();
    bad.word.instructions[1].inputs[0] = bad.word.instructions[0].inputs[0];
    assert!(validate::scalar_pass(&before, &bad, &[]).is_err());
}

#[test]
fn static_shift_and_divisor_proofs_are_operand_specific() {
    for (body, shift_guard, div_guard) in [
        ("13 lshift", false, false),
        ("32 lshift", true, false),
        ("swap lshift", true, false),
        ("7 /", false, false),
        ("0 /", false, true),
    ] {
        let args = if body.starts_with("swap") {
            "i32 i32"
        } else {
            "i32"
        };
        let src = format!(
            ": op ( {args} -- i32 ) {body} ; : main ( -- i32 ) {} op ;",
            if args == "i32 i32" { "1 3" } else { "3" }
        );
        let module = crate::check(&src).unwrap();
        for machine in [
            NativeMachine::MacArm64,
            NativeMachine::LinuxArm64,
            NativeMachine::LinuxX86_64,
        ] {
            let asm = emit_native_optimized(
                &module,
                Contracts::Off,
                machine,
                CommandSteps::Unlimited,
                Level::One,
            )
            .unwrap();
            assert_eq!(asm.contains("kf_bad_shift"), shift_guard, "{body}");
            assert_eq!(asm.contains("kf_zero_divisor"), div_guard, "{body}");
        }
    }
}

#[test]
fn small_call_trees_inline_with_a_fixed_module_allowance() {
    use std::fmt::Write;
    let mut src = ": w0 ( i32 -- i32 ) 1+ ;
"
    .to_string();
    for i in 1..18 {
        writeln!(src, ": w{i} ( i32 -- i32 ) w{} w{} ;", i - 1, i - 1).unwrap();
    }
    src.push_str(": main ( -- i32 ) 0 w17 ;");
    let module = crate::check(&src).unwrap();
    let words = module.words();
    let mut remaining = 100;
    let mut size = 0;
    for (id, word) in words.iter().enumerate() {
        let p = Lowered::new(
            words,
            id,
            Level::One,
            word.output.as_slice(),
            &mut remaining,
        )
        .unwrap();
        size += p.sites.len() - word.instructions.len();
    }
    assert!(size > 0 && size <= 100);
    let p = plan(words, Level::One);
    assert!(
        p.word
            .instructions
            .iter()
            .any(|i| matches!(i.op, Op::Call(_)))
    );
}

#[test]
fn an_empty_physical_block_and_an_inlined_call_keep_their_source_charges() {
    let module =
        crate::check(": forty ( -- i32 ) 40 ; : main ( -- i32 ) 3 7 swap - drop forty 2 + ;")
            .unwrap();
    let p = plan(module.words(), Level::One);
    assert_eq!(p.sites.iter().map(|s| s.weight).sum::<u32>(), 9);
    assert_eq!(
        p.word
            .instructions
            .iter()
            .filter(|i| i.op != Op::Swap)
            .count(),
        1
    );
    assert!(p.word.instructions.iter().any(|i| i.op == Op::Integer(42)));
    assert_eq!(p.word.output.unwrap().ty, Type::I32);
}
