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

    let text = include_str!("../../examples/text.kf");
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
        (": 42 ( -- ) ;", "word name"),
        (": word -- ) ;", "expected `(`"),
        (": word ( i32 ) ;", "expected `--`"),
        (": word ( bad -- ) ;", "type"),
        (": word ( -- i32 i32 ) ;", "expected `)`"),
        (": word ( -- ) : next ( -- ) ;", "delimiter"),
        (": word ( -- ) -2147483649 ;", "i32"),
        (": word ( -- ) 2147483648 ;", "i32"),
        (": word ( -- ) +2147483648 ;", "integer"),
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

#[test]
fn forth_names_and_numbers_are_disjoint() {
    for name in [
        "Double-It",
        "ready?",
        "addr!",
        "@+",
        "-rot",
        "2*",
        "2abc",
        "0<>",
    ] {
        let src = format!(": {name} ( -- ) {name} ;");
        let program = parse(&src).unwrap();
        assert_eq!(program[0].name.value, name);
        assert_eq!(program[0].body[0].value, Token::Word(name));
    }
    for name in [
        "0",
        "-1",
        "+23",
        "2147483648",
        "--",
        "na:me",
        "bad;",
        "café",
    ] {
        assert!(parse(&format!(": {name} ( -- ) ;")).is_err(), "{name}");
    }
}

#[test]
fn comments_skip_raw_text_and_preserve_original_utf8_spans() {
    let src =
        "( intro \" ; )\r\nExPorT : t ( I32 -- i32 ) \\ ; ( \" 🌻\r\n( ;\n next ) -5 + ; \\ end";
    let program = parse(src).unwrap();
    assert!(program[0].exported);
    assert_eq!(program[0].body.len(), 2);
    assert_eq!(&src[program[0].body[0].span.clone()], "-5");
    let input = parse_input(r#""A ( text ) \ B" ( ignored ) 3"#, true).unwrap();
    assert_eq!(input.expression[0].value, Token::Text(r#"A ( text ) \ B"#));
    let bad = ": fail ( -- ) ( unfinished ;";
    let err = parse(bad).unwrap_err();
    assert_eq!(err.span, bad.len()..bad.len());
    assert!(err.message.contains("comment"));
    assert!(parse(": no ( just a comment ) ;").is_err());
}

#[test]
fn conditional_grammar_preserves_delimiters_and_rejects_unbalanced_blocks() {
    let src = ": w ( -- ) 1 iF 0 IF \"THEN\" ( ELSE ) eLsE 2 THEN \\ THEN\n ELSE 3 ThEn ;";
    let words = parse(src).unwrap();
    assert_eq!(words[0].body.len(), 2);
    let outer = &words[0].body[1];
    assert_eq!(&src[outer.span.clone()], "iF");
    let Token::If(block) = &outer.value else {
        panic!()
    };
    let Token::If(inner) = &block.when_true[1].value else {
        panic!()
    };
    assert_eq!(inner.when_true[0].value, Token::Text("THEN"));
    assert_eq!(&src[inner.otherwise.clone().unwrap()], "eLsE");
    assert_eq!(&src[inner.end.clone()], "THEN");
    assert_eq!(&src[block.otherwise.clone().unwrap()], "ELSE");
    assert_eq!(&src[block.end.clone()], "ThEn");
    assert_eq!(block.when_false[0].value, Token::Integer(3));
    for (s, problem, location) in [
        (": w ( -- ) THEN ;", "without IF", "THEN"),
        (": w ( -- ) else ;", "without IF", "else"),
        (": w ( -- ) IF else ELSE THEN ;", "duplicate ELSE", "ELSE"),
        (": w ( -- ) IF 2 ;", "THEN", ";"),
        (": w ( -- ) IF 2", "THEN", ""),
        (": w ( -- ) IF : next ( -- ) ;", "THEN", ":"),
    ] {
        let e = parse(s).unwrap_err();
        assert_eq!(&s[e.span], location);
        assert!(e.message.contains(problem), "{}", e.message);
    }
    for name in ["If", "ELSE", "then"] {
        assert!(
            parse(&format!(": {name} ( -- ) ;"))
                .unwrap_err()
                .message
                .contains("reserved")
        );
    }
    for n in [32, 33] {
        let s = format!(": w ( -- ) {}{};", "IF ".repeat(n), "THEN ".repeat(n));
        assert_eq!(parse(&s).is_ok(), n == 32);
    }
}

#[test]
fn loop_markers_nest_with_conditionals_and_ignore_literal_text() {
    let src = ": x ( -- ) bEgIn ( UNTIL ) 0 WhiLe IF \"repeat\" ELSE \\ UNTIL\n BEGIN 1 UNTIL THEN REpeat ;";
    let words = parse(src).unwrap();
    assert_eq!(words[0].body.len(), 1);
    let outer = &words[0].body[0];
    assert_eq!(&src[outer.span.clone()], "bEgIn");
    let Token::Loop(block) = &outer.value else {
        panic!()
    };
    let body = block.while_body.as_ref().unwrap();
    assert_eq!(&src[body.span.clone()], "WhiLe");
    assert_eq!(&src[block.end.clone()], "REpeat");
    let Token::If(conditional) = &body.value[0].value else {
        panic!()
    };
    let Token::Loop(inner) = &conditional.when_false[0].value else {
        panic!()
    };
    assert!(inner.while_body.is_none());
    assert_eq!(&src[inner.end.clone()], "UNTIL");
    for (s, why) in [
        ("WHILE", "without BEGIN"),
        ("until", "without BEGIN"),
        ("repeat", "without BEGIN"),
        ("BEGIN 0 REPEAT", "WHILE"),
        ("BEGIN WHILE WHILE", "duplicate WHILE"),
        ("BEGIN 1 WHILE UNTIL", "REPEAT"),
        ("BEGIN 1 WHILE", "REPEAT"),
        ("BEGIN 1", "UNTIL"),
        ("BEGIN 1 ;", "UNTIL"),
        ("BEGIN IF UNTIL", "THEN"),
        ("BEGIN 1 THEN", "UNTIL"),
    ] {
        let e = parse_input(s, true).err().unwrap();
        assert!(e.message.contains(why), "{s}: {e:?}");
    }
    for word in ["BEGIN", "while", "REPEAT", "Until"] {
        assert!(
            parse(&format!(": {word} ( -- ) ;"))
                .unwrap_err()
                .message
                .contains("reserved")
        );
    }
    let too_deep = format!("{}BEGIN 1 UNTIL {}", "1 IF ".repeat(32), "THEN ".repeat(32));
    assert!(
        parse_input(&too_deep, true)
            .err()
            .unwrap()
            .message
            .contains("nesting")
    );
}

#[test]
fn integer_declarations_keep_the_name_and_initializer_spans() {
    let source = "-7 ( offset ) CONSTANT Base\n3 variable sum";
    let defs = parse(source).unwrap();
    assert_eq!(defs.len(), 2);
    assert_eq!(&source[defs[0].name.span.clone()], "Base");
    assert_eq!(&source[defs[1].name.span.clone()], "sum");
    assert_eq!(defs[1].end.end, source.len());
    assert!(parse("2147483648 variable x").is_err());
    assert!(parse("7 constant 88").is_err());
    assert!(parse("7 constant").is_err());
}

#[test]
fn test_blocks_preserve_boundaries_and_prompt_continuation() {
    let source =
        "test: A T{ 0 IF 1 ELSE 2 THEN -> 2 }T ( }T ) T{ \"->\" drop -> }T ; : x ( -- i32 ) 1 ;";
    assert_eq!(parse(source).unwrap().len(), 1);
    assert!(parse("TEST: square t{ 1 0 / -> TRAP }t ;").is_ok());
    let open = "test: x T{ 1 ->";
    assert_eq!(
        parse_input(open, true).err().unwrap().span.start,
        open.len()
    );
    assert_eq!(&open[parse(open).unwrap_err().span], "T{");
    for bad in [
        "T{ 1 -> 2 -> 3 }T",
        "T{ -> trap 1 }T",
        "T{ trap -> 3 }T",
        "T{ 0 IF -> THEN -> }T",
        "T{ 1 }T",
        "T{ -> ;",
        "",
    ] {
        assert!(parse(&format!("test: x {bad} ;")).is_err(), "{bad}");
    }
    for name in ["T{", "}t", "->", "TrAp", "test:"] {
        assert!(parse(&format!(": {name} ( -- i32 ) 0 ;")).is_err());
    }
}

#[test]
fn specification_sites_and_delimiters() {
    let file = ": f ( x i32 -- r i32 ) requires{ x } ensures{ r\n } ; law: p ( n i32 -- i32 ) assume{ n } n f ;";
    assert_eq!(parse(file).unwrap().len(), 1);
    let prompt = ": f ( -- i32 ) ensures{ 1";
    assert_eq!(
        parse_input(prompt, true).err().unwrap().span.start,
        prompt.len()
    );
    let bad = "law: p ( n i32 -- i32 ) assume{ n";
    assert_eq!(&bad[parse(bad).unwrap_err().span], "assume{");
    for name in ["law:", "requires{", "ensures{", "assume{"] {
        assert!(parse(&format!(": {name} ( -- ) ;")).is_err());
    }
    for bad in [
        ": f ( -- ) 1 requires{ 1 } ;",
        ": f ( -- ) assume{ 1 } ;",
        "law: p ( -- i32 ) ensures{ 1 } 0 ;",
    ] {
        assert!(parse(bad).is_err());
    }
}

#[test]
fn goal_options_are_delimited_and_incomplete_input_waits() {
    let source = r#"module: M pub GoAl: a ( i32 -- i32 ) " ; T{ -> " UsInG: dup drop loops: allow T{ 2 a -> 2 }T ; ;module"#;
    let input = parse_input(source, false).unwrap();
    let g = &input.goals[0];
    assert_eq!(g.path, "m::a");
    assert_eq!(g.cases.len(), 1);
    assert_eq!(g.using.len(), 2);
    assert_eq!(g.intent.as_ref().unwrap().value, " ; T{ -> ");
    assert!(g.loops.is_some());
    for tail in [
        "using: dup using: drop ;",
        "loops: yes ;",
        "using: ;",
        "T{ 1 a -> 1 }T dup ;",
        "loops: allow Loops: allow ;",
    ] {
        assert!(
            parse(&format!("goal: a ( i32 -- i32 ) {tail}")).is_err(),
            "{tail}"
        );
    }
    for tail in ["", "using:", "loops:", "T{ 2 a ->", "requires{"] {
        let s = format!("goal: a ( i32 -- i32 ) {tail}");
        assert_eq!(parse_input(&s, true).err().unwrap().span.start, s.len());
    }
    for word in ["goal:", "UsInG:", "LOOPS:"] {
        assert!(parse(&format!(": {word} ( -- ) ;")).is_err());
    }
    assert!(goals::body("1 ; : escape ( -- )").is_err());
    assert!(goals::body("1 \\ hidden").is_err());
}
