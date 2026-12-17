use super::*;

#[test]
fn parses_both_contract_examples_with_exact_spans() {
    let math = include_str!("../../examples/math.kf");
    let words = parse(math).unwrap();
    assert_eq!(words.len(), 3);
    assert_eq!(words[1].name.value, "calculate");
    assert_eq!(&math[words[1].name.span.clone()], "calculate");
    assert!(words[1].exported);
    assert_eq!(words[1].inputs.len(), 2);
    assert_eq!(words[1].output.as_ref().unwrap().value, Type::I32);
    assert!(!words[2].exported);
    assert_eq!(words[2].body[0].value, Token::Integer(3));
    assert_eq!(&math[words[2].end.clone()], ";");

    let text = include_str!("../../tests/fixtures/text.kf");
    let words = parse(text).unwrap();
    assert_eq!(words[0].inputs[0].value, Type::String);
    let body = &words[1].body;
    assert_eq!(body[0].value, Token::Text("Hi"));
    assert_eq!(body[3].value, Token::Word("&mut"));
    assert_eq!(body[6].value, Token::Word("&"));
}

#[test]
fn handles_whitespace_empty_effects_and_literal_boundaries() {
    let source = ": w\t( -- )\r\n \"hé ; ( )\" \"\" -2147483648 +2147483647 ;";
    let words = parse(source).unwrap();
    assert!(words[0].inputs.is_empty());
    assert!(words[0].output.is_none());
    let body = &words[0].body;
    assert_eq!(body[0].value, Token::Text("hé ; ( )"));
    assert_eq!(&source[body[0].span.clone()], "\"hé ; ( )\"");
    assert_eq!(body[1].value, Token::Text(""));
    assert_eq!(body[2].value, Token::Integer(i32::MIN));
    assert_eq!(body[3].value, Token::Integer(i32::MAX));
}

#[test]
fn rejects_malformed_definitions_and_literals() {
    for (src, problem) in [
        ("", "definition"),
        ("export name", "expected `:`"),
        (": 4bad ( -- ) ;", "word name"),
        (": word -- ) ;", "expected `(`"),
        (": word ( i32 ) ;", "expected `--`"),
        (": word ( bad -- ) ;", "type"),
        (": word ( -- i32 i32 ) ;", "expected `)`"),
        (": word ( -- ) : next ( -- ) ;", "delimiter"),
        (": word ( -- ) -2147483649 ;", "i32"),
        (": word ( -- ) 2147483648 ;", "i32"),
        (": word ( -- ) 2abc ;", "integer"),
        (": word ( -- ) \"x\"dup ;", "whitespace"),
        (": word ( -- ) \"x\ny\" ;", "unterminated"),
        (": word ( -- ) \"x", "unterminated"),
    ] {
        let err = parse(src).unwrap_err();
        assert!(err.message.contains(problem), "{src:?} gave {err:?}");
    }
}

#[test]
fn missing_terminator_points_to_eof() {
    let source = ": square ( i32 -- i32 ) dup *\n";
    let err = parse(source).unwrap_err();
    assert_eq!(err.span, source.len()..source.len());
    assert!(err.message.contains("expected `;`"));
}
