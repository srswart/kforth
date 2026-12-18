use super::*;
use crate::checker::submission;

fn run(source: &str) -> Result<Vec<Value>, &'static str> {
    execute(&submission(source, &[]).unwrap(), &[])
}

#[test]
fn interpreter_matches_wrapping_calls_and_preserves_the_prefix() {
    assert_eq!(
        run(": sq ( i32 -- i32 ) dup * ; 2147483647 1 + 7 sq").unwrap(),
        [Value::Int(i32::MIN), Value::Int(49)]
    );
}

#[test]
fn shuffling_owners_and_releasing_references_preserves_identity() {
    let result = run(r#": change ( String -- String ) &mut "!" push ;
        "é" string clone change & swap & len drop swap len"#)
    .unwrap();
    assert_eq!(
        result,
        [
            Value::Owned(Rc::new("é".into())),
            Value::Owned(Rc::new("é!".into())),
            Value::Int(3)
        ]
    );
    let next = submission(
        "drop &mut swap swap \"?\" push",
        &[Type::String, Type::String, Type::I32],
    )
    .unwrap();
    assert_eq!(
        execute(&next, &result).unwrap()[1],
        Value::Owned(Rc::new("é!?".into()))
    );
    assert_eq!(result[1], Value::Owned(Rc::new("é!".into())));
}

#[test]
fn exponential_expansion_is_bounded() {
    let mut s = String::from(": w0 ( -- ) ; ");
    for i in 1..24 {
        s.push_str(&format!(": w{i} ( -- ) w{0} w{0} ; ", i - 1));
    }
    assert!(run(&(s + "w23")).unwrap_err().contains("budget"));
}

#[test]
fn snapshots_keep_reads_cheap_and_writes_independent() {
    let original = run("sample").unwrap();
    let saved = match &original[0] {
        Value::Image(img) => img,
        _ => unreachable!(),
    };
    let execute_next = |s: &str| execute(&submission(s, &[Type::Image]).unwrap(), &original);
    let read = execute_next("& 0 0 red").unwrap();
    assert_eq!(read[1], Value::Int(255));
    assert!(matches!(&read[0],Value::Image(img) if Rc::ptr_eq(saved,img)));
    let copy = execute_next("clone").unwrap();
    assert!(matches!(&copy[1],Value::Image(img) if !Rc::ptr_eq(saved,img)));
    for expr in ["&mut invert", "grayscale"] {
        let result = execute_next(expr).unwrap();
        assert!(matches!(&result[0],Value::Image(img) if !Rc::ptr_eq(saved,img)));
        assert!(
            execute_next(&format!("{expr} & -1 0 red"))
                .unwrap_err()
                .contains("bounds")
        );
        assert_eq!(saved.red(0, 0), Ok(255));
    }
}

#[test]
fn charge_each_pass_and_only_one_snapshot_copy() {
    let original = run("sample").unwrap();
    let code = submission(
        "&mut invert grayscale & width drop & height",
        &[Type::Image],
    )
    .unwrap();
    let bytes = 256 * 256 * 4;
    let mut machine = Machine {
        words: &[],
        steps: 100,
        image_work: 3 * bytes,
        bytes: 0,
    };
    let mut slots = vec![Some(original[0].clone())];
    machine.run(&code.instructions, &mut slots, 0, 0).unwrap();
    assert_eq!(machine.image_work, 0);
    assert_eq!(slots[code.outputs[1].id], Some(Value::Int(256)));
    let sample = submission("sample clone drop", &[]).unwrap();
    machine.image_work = 2 * bytes - 1;
    assert_eq!(
        machine.run(&sample.instructions, &mut vec![], 0, 0),
        Err("image work budget exceeded")
    );
}

#[test]
fn image_calls_release_owners_and_temporary_snapshots() {
    let code = submission(
        ": negative ( Image -- Image ) &mut invert ; clone negative drop drop",
        &[Type::Image],
    )
    .unwrap();
    for _ in 0..4 {
        let input = run("sample").unwrap();
        let Value::Image(img) = &input[0] else {
            unreachable!()
        };
        let weak = Rc::downgrade(img);
        assert!(execute(&code, &input).unwrap().is_empty());
        assert_eq!(Rc::strong_count(img), 1);
        assert_eq!(img.pixels(), Image::sample().pixels());
        drop(input);
        assert!(weak.upgrade().is_none());
    }
}
