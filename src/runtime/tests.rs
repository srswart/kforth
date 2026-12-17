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
