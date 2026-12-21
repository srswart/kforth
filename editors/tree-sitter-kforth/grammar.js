// The editor needs stable token boundaries even while a body is incomplete.
// The checker owns control flow, name resolution and stack effects.
module.exports = grammar({
  name: "kforth",
  extras: $ => [/\s/, $.line_comment],
  rules: {
    source_file: $ => repeat(choice(
      $.definition, $.comment, $.number, $.string, $.word,
    )),
    // Parse just the header. Keep the following words visible during an edit.
    definition: $ => seq(choice(":", alias(/[Gg][Oo][Aa][Ll]:/, $.word), alias(/[Ll][Aa][Ww]:/, $.word)), field("name", $.word), $.effect),
    effect: _ => /\([^)]*\)/,
    comment: _ => /\([^)]*\)/,
    line_comment: _ => /\\[^\n\r]*/,
    string: _ => token(prec(1, choice(/"[^"\n\r]*"/, /r#"(?:[^"\n\r]|"+[^"#\n\r])*"+#/))),
    number: _ => /[+-]?[0-9]+/,
    // Match 0= as a single word while letting an exact integer win a tie.
    word: _ => /[^\s("\\][^\s]*/,
  },
});
