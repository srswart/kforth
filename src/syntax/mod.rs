//! Parse one source file, borrowing names and literal text from the input.

use crate::{Diagnostic, Span};

#[derive(Debug)]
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
        if interactive && (!expression.is_empty() || !matches!(first.value, "export" | ":")) {
            expression.push(first.instruction()?);
            continue;
        }
        let exported = first.value == "export";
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
        let rest = self.source[self.offset..].trim_start();
        let start = self.source.len() - rest.len();
        self.scan(rest, start)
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

    fn definition(&mut self, exported: bool) -> Result<Definition<'a>, Diagnostic> {
        let name = self.next()?;
        if !identifier(name.value) {
            return Err(Diagnostic::new(name.span, "expected a word name"));
        }
        self.next()?.expect("(")?;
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
                _ => body.push(token.instruction()?),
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

fn identifier(text: &str) -> bool {
    let mut bytes = text.bytes();
    matches!(bytes.next(), Some(b'a'..=b'z' | b'A'..=b'Z' | b'_'))
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

impl<'a> Spanned<&'a str> {
    fn expect(self, token: &str) -> Result<(), Diagnostic> {
        if self.value != token {
            return Err(Diagnostic::new(self.span, format!("expected `{token}`")));
        }
        Ok(())
    }

    fn ty(self) -> Result<Spanned<Type>, Diagnostic> {
        let value = match self.value {
            "i32" => Type::I32,
            "String" => Type::String,
            "Image" => Type::Image,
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
            "+" | "*" | "&" | "&mut" => Token::Word(text),
            _ if identifier(text) => Token::Word(text),
            _ if text.starts_with('"') => Token::Text(&text[1..text.len() - 1]),
            _ if text.starts_with(['+', '-']) || text.as_bytes()[0].is_ascii_digit() => {
                Token::Integer(text.parse().map_err(|_| {
                    Diagnostic::new(self.span.clone(), "expected a signed 32-bit integer (i32)")
                })?)
            }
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
