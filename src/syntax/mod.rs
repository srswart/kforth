//! Parse one source file, borrowing names and literal text from the input.

use crate::{Diagnostic, Span};

#[derive(Debug, PartialEq, Eq)]
pub struct Spanned<T> {
    pub value: T,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    String,
    Image,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    I32,
    String,
    /// The type of a literal. User-defined signatures cannot name it.
    Str,
    Image,
    Shared(Resource),
    Exclusive(Resource),
}

impl Type {
    pub fn resource(self) -> Option<Resource> {
        match self {
            Self::Image => Some(Resource::Image),
            Self::String => Some(Resource::String),
            _ => None,
        }
    }

    pub fn is_copy(self) -> bool {
        matches!(self, Self::I32 | Self::Str)
    }
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::I32 => "i32",
            Self::String => "String",
            Self::Str => "str",
            Self::Image => "Image",
            Self::Shared(Resource::String) => "&String",
            Self::Exclusive(Resource::String) => "&mut String",
            Self::Shared(Resource::Image) => "&Image",
            Self::Exclusive(Resource::Image) => "&mut Image",
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Token<'a> {
    Integer(i32),
    Text(&'a str),
    Word(&'a str),
    /// The enclosing token carries the span of IF itself.
    If(Box<Conditional<'a>>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Conditional<'a> {
    pub when_true: Vec<Spanned<Token<'a>>>,
    pub otherwise: Option<Span>,
    pub when_false: Vec<Spanned<Token<'a>>>,
    pub end: Span,
}

#[derive(Debug)]
pub struct Definition<'a> {
    pub exported: bool,
    pub name: Spanned<&'a str>,
    pub inputs: Vec<Spanned<Type>>,
    pub output: Option<Spanned<Type>>,
    pub body: Vec<Spanned<Token<'a>>>,
    pub end: Span,
}

pub fn parse(source: &str) -> Result<Vec<Definition<'_>>, Diagnostic> {
    Ok(parse_input(source, false)?.definitions)
}

pub(crate) struct Input<'a> {
    pub definitions: Vec<Definition<'a>>,
    pub expression: Vec<Spanned<Token<'a>>>,
}

pub(crate) fn parse_input(source: &str, interactive: bool) -> Result<Input<'_>, Diagnostic> {
    let mut parser = Parser { source, offset: 0 };
    let mut definitions = Vec::new();
    let mut expression = Vec::new();
    loop {
        let first = parser.next()?;
        if first.value.is_empty() {
            if definitions.is_empty() && !interactive {
                return Err(Diagnostic::new(first.span, "expected a word definition"));
            }
            return Ok(Input {
                definitions,
                expression,
            });
        }
        let exported = first.value.eq_ignore_ascii_case("export");
        if interactive && (!expression.is_empty() || (!exported && first.value != ":")) {
            // In `see IF` the second token is a name, not the start of a block.
            let inspecting = definitions.is_empty()
                && matches!(expression.as_slice(), [Spanned { value: Token::Word(cmd), .. }] if cmd.eq_ignore_ascii_case("see"));
            expression.push(if inspecting {
                first.instruction()?
            } else {
                parser.instruction(first, 0)?
            });
            continue;
        }
        if exported {
            parser.next()?.expect(":")?;
        } else {
            first.expect(":")?;
        }
        definitions.push(parser.definition(exported)?);
    }
}

struct Parser<'a> {
    source: &'a str,
    offset: usize,
}

impl<'a> Parser<'a> {
    // An empty slice at EOF gives missing delimiters an exact insertion point.
    fn next(&mut self) -> Result<Spanned<&'a str>, Diagnostic> {
        self.next_token(true)
    }

    fn next_token(&mut self, allow_paren_comment: bool) -> Result<Spanned<&'a str>, Diagnostic> {
        loop {
            let rest = self.source[self.offset..].trim_start();
            let start = self.source.len() - rest.len();
            if rest.starts_with('\\') {
                self.offset = start + rest.find(['\r', '\n']).unwrap_or(rest.len());
            } else if allow_paren_comment && rest.starts_with('(') {
                let end = rest.find(')').ok_or_else(|| {
                    let eof = self.source.len();
                    Diagnostic::new(eof..eof, "unterminated parenthesis comment")
                })?;
                self.offset = start + end + 1;
            } else {
                return self.scan(rest, start);
            }
        }
    }

    fn scan(&mut self, rest: &'a str, start: usize) -> Result<Spanned<&'a str>, Diagnostic> {
        let len = if let Some(text) = rest.strip_prefix('"') {
            let stop = text.find(['"', '\n', '\r']).unwrap_or(text.len());
            if !text[stop..].starts_with('"') {
                return Err(Diagnostic::new(
                    start..start + 1 + stop,
                    "unterminated string literal",
                ));
            }
            let end = stop + 2;
            if !rest[end..].is_empty() && !rest[end..].starts_with(char::is_whitespace) {
                return Err(Diagnostic::new(
                    start..start + end,
                    "expected whitespace after string literal",
                ));
            }
            end
        } else {
            rest.find(char::is_whitespace).unwrap_or(rest.len())
        };
        self.offset = start + len;
        Ok(Spanned {
            value: &rest[..len],
            span: start..self.offset,
        })
    }

    fn instruction(
        &mut self,
        token: Spanned<&'a str>,
        depth: usize,
    ) -> Result<Spanned<Token<'a>>, Diagnostic> {
        if token.value.eq_ignore_ascii_case("else") || token.value.eq_ignore_ascii_case("then") {
            return Err(Diagnostic::new(token.span, "control delimiter without IF"));
        }
        if !token.value.eq_ignore_ascii_case("if") {
            return token.instruction();
        }
        if depth >= 32 {
            return Err(Diagnostic::new(token.span, "IF nesting exceeds 32 levels"));
        }
        let mut when_true = Vec::new();
        let mut when_false = Vec::new();
        let mut otherwise = None;
        let end = loop {
            let next = self.next()?;
            if next.value.eq_ignore_ascii_case("then") {
                break next.span;
            }
            if next.value.eq_ignore_ascii_case("else") {
                if otherwise.is_some() {
                    return Err(Diagnostic::new(next.span, "duplicate ELSE in IF"));
                }
                otherwise = Some(next.span);
                continue;
            }
            if matches!(next.value, "" | ";" | ":") {
                return Err(Diagnostic::new(next.span, "expected `THEN` to close IF"));
            }
            let arm = if otherwise.is_some() {
                &mut when_false
            } else {
                &mut when_true
            };
            arm.push(self.instruction(next, depth + 1)?);
        };
        Ok(Spanned {
            span: token.span,
            value: Token::If(Box::new(Conditional {
                when_true,
                otherwise,
                when_false,
                end,
            })),
        })
    }

    fn definition(&mut self, exported: bool) -> Result<Definition<'a>, Diagnostic> {
        let name = self.next()?;
        if ["if", "else", "then"]
            .iter()
            .any(|w| name.value.eq_ignore_ascii_case(w))
        {
            return Err(Diagnostic::new(name.span, "reserved control word name"));
        }
        if !identifier(name.value) {
            return Err(Diagnostic::new(name.span, "expected a word name"));
        }
        // The first parenthesis after a name always opens its typed effect.
        self.next_token(false)?.expect("(")?;
        let mut inputs = Vec::new();
        loop {
            let input = self.next()?;
            match input.value {
                "--" => break,
                ")" | "" => {
                    return Err(Diagnostic::new(input.span, "expected `--` in stack effect"));
                }
                _ => inputs.push(input.ty()?),
            }
        }
        let output = self.next()?;
        let output = if output.value == ")" {
            None
        } else {
            let ty = output.ty()?;
            self.next()?.expect(")")?;
            Some(ty)
        };
        let mut body = Vec::new();
        let end = loop {
            let token = self.next()?;
            match token.value {
                ";" => break token.span,
                "" => {
                    return Err(Diagnostic::new(
                        token.span,
                        "expected `;` to end definition",
                    ));
                }
                ":" | "(" | ")" | "--" => {
                    return Err(Diagnostic::new(
                        token.span,
                        "unexpected delimiter in word body",
                    ));
                }
                _ => body.push(self.instruction(token, 0)?),
            }
        };
        Ok(Definition {
            exported,
            name,
            inputs,
            output,
            body,
            end,
        })
    }
}

fn decimal(text: &str) -> bool {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

fn identifier(text: &str) -> bool {
    !text.is_empty()
        && text != "--"
        && !decimal(text)
        && text
            .bytes()
            .all(|b| b.is_ascii_graphic() && !b":;()\"\\".contains(&b))
}

impl<'a> Spanned<&'a str> {
    fn expect(self, token: &str) -> Result<(), Diagnostic> {
        if self.value != token {
            return Err(Diagnostic::new(self.span, format!("expected `{token}`")));
        }
        Ok(())
    }

    fn ty(self) -> Result<Spanned<Type>, Diagnostic> {
        let value = match self.value.to_ascii_lowercase().as_str() {
            "i32" => Type::I32,
            "string" => Type::String,
            "image" => Type::Image,
            _ => {
                return Err(Diagnostic::new(
                    self.span,
                    "expected type `i32`, `String` or `Image`",
                ));
            }
        };
        Ok(Spanned {
            value,
            span: self.span,
        })
    }

    fn instruction(self) -> Result<Spanned<Token<'a>>, Diagnostic> {
        let text = self.value;
        let value = match text {
            _ if identifier(text) => Token::Word(text),
            _ if text.starts_with('"') => Token::Text(&text[1..text.len() - 1]),
            _ if decimal(text) => Token::Integer(text.parse().map_err(|_| {
                Diagnostic::new(self.span.clone(), "expected a signed 32-bit integer (i32)")
            })?),
            _ => return Err(Diagnostic::new(self.span, "expected a word or literal")),
        };
        Ok(Spanned {
            value,
            span: self.span,
        })
    }
}

#[cfg(test)]
mod tests;
