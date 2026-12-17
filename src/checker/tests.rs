use super::*;
use crate::check;

fn i32_value(id: usize) -> Value {
    Value { id, ty: Type::I32 }
}

#[test]
fn lowers_the_math_example_in_definition_order() {
    let source = include_str!("../../examples/math.kf");
    let module = check(source).unwrap();
    let [square, calculate, main] = module.words() else {
        panic!("expected three words")
    };
    assert_eq!(square.name, "square");
    assert!(square.exported && calculate.exported && !main.exported);
    assert_eq!(square.inputs, [i32_value(0)]);
    let dup = &square.instructions[0];
    assert_eq!(dup.op, Op::Dup);
    assert_eq!(dup.inputs, square.inputs);
    assert_eq!(dup.outputs, [i32_value(0), i32_value(1)]);
    let mul = &square.instructions[1];
    assert_eq!(mul.op, Op::Multiply);
    assert_eq!(mul.inputs, dup.outputs);
    assert_eq!(mul.outputs, [i32_value(2)]);
    assert_eq!(square.output, Some(i32_value(2)));
    assert_eq!(calculate.instructions[0].op, Op::Add);
    assert_eq!(calculate.instructions[1].op, Op::Call(0));
    assert_eq!(main.instructions[0].op, Op::Integer(3));
    let call = &main.instructions[2];
    assert_eq!(&source[call.span.clone()], "calculate");
    assert_eq!(call.op, Op::Call(1));
    assert_eq!(call.inputs, [i32_value(0), i32_value(1)]);
    assert_eq!(call.outputs, [i32_value(2)]);
    assert_eq!(main.output, Some(i32_value(2)));
}

#[test]
fn shuffles_and_calls_preserve_the_prefix_and_use_fresh_results() {
    let source = ": identity ( i32 -- i32 ) ;
                  : discard ( i32 -- ) drop ;
                  : test ( -- i32 ) 11 22 swap identity discard ;";
    let module = check(source).unwrap();
    let word = &module.words()[2];
    assert_eq!(word.instructions[2].outputs, [i32_value(1), i32_value(0)]);
    assert_eq!(word.instructions[3].inputs, [i32_value(0)]);
    assert_eq!(word.instructions[3].outputs, [i32_value(2)]);
    assert!(word.instructions[4].outputs.is_empty());
    assert_eq!(word.output, Some(i32_value(1)));
}

#[test]
fn allows_library_only_sources_and_empty_effects() {
    check(": noop ( -- ) ; export : run ( -- ) noop ;").unwrap();
    check("export : value ( -- i32 ) -2147483648 ;").unwrap();
}

fn rejects(source: &str, token: &str, reason: &str) {
    let error = check(source).unwrap_err();
    assert_eq!(&source[error.span.clone()], token, "{error:?}");
    assert!(error.message.contains(reason), "{source:?} gave {error:?}");
}

#[test]
fn each_definition_is_checked_in_isolation() {
    for body in ["dup", "1 +", "swap", "drop", "1 *"] {
        rejects(
            &format!(": broken ( -- ) {body} ;"),
            body.split_whitespace().last().unwrap(),
            "underflow",
        );
    }
    rejects(
        ": bad ( -- ) drop ; : caller ( -- ) 1 bad ;",
        "drop",
        "underflow",
    );
    rejects(
        ": plus ( i32 i32 -- i32 ) + ; : w ( -- i32 ) 3 plus ;",
        "plus",
        "underflow",
    );
    rejects(": w ( i32 -- i32 ) dup ;", ";", "expected 1");
    rejects(": w ( -- i32 ) ;", ";", "expected 1");
    rejects(": w ( -- ) 3 ;", ";", "expected 0");
}

#[test]
fn rejects_name_and_host_contract_violations() {
    rejects(": w ( -- ) ; : w ( -- ) ;", "w", "duplicate");
    for name in [
        "dup", "swap", "drop", "string", "export", "String", "i32", "len",
    ] {
        rejects(&format!(": {name} ( -- ) ;"), name, "reserved");
    }
    rejects(": w ( -- ) missing ;", "missing", "unknown");
    rejects(": w ( -- ) w ;", "w", "recursive");
    rejects(": w ( -- ) next ; : next ( -- ) ;", "next", "forward");
    rejects("export : main ( -- i32 ) 0 ;", "main", "private");
    rejects(": main ( i32 -- i32 ) ;", "main", "( -- i32 )");
    rejects("export : bad ( String -- ) drop ;", "String", "export");
    rejects("export : bad ( -- String ) ;", "String", "export");
}

#[test]
fn explicitly_defers_string_operations_and_borrows() {
    rejects(": w ( String -- ) drop ;", "String", "Phase 3");
    rejects(": w ( -- ) \"hi\" drop ;", "\"hi\"", "Phase 3");
    for name in ["string", "append", "push", "&", "&mut", "clone", "len"] {
        rejects(&format!(": w ( -- ) {name} ;"), name, "Phase 3");
    }
}
