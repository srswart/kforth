//! Parse one source file, borrowing names and literal text from the input.

mod contracts;
pub use contracts::{Clause, Specification};
mod assertions;
pub(crate) mod goals;
pub(crate) use assertions::Test;
mod modules;
pub(crate) use modules::{Namespaces, library_header};
mod options;
pub use options::OptionType;
mod records;
use crate::{Diagnostic, Span};
use records::Records;
pub use records::{RecordType, SequenceType};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spanned<T> {
    pub value: T,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    Optional(OptionType),
    Sequence(SequenceType),
    Record(RecordType),
    String,
    Image,
    Buffer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element {
    Button,
    Label,
    Canvas,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Optional(OptionType),
    Sequence(SequenceType),
    Element(Element),
    Parameter(u8),
    Record(RecordType),
    I32,
    Cell,
    BufferCell,
    /// First eligible word with this effect in the current dictionary.
    Xt(usize),
    Task(Transfer),
    Sender(Transfer),
    Receiver(Transfer),
    Sending(Transfer),
    String,
    /// The type of a literal. User-defined signatures cannot name it.
    Str,
    Image,
    Buffer,
    Shared(Resource),
    Exclusive(Resource),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transfer {
    Int,
    Text,
    Record(RecordType),
}

impl Transfer {
    pub fn ty(self) -> Type {
        match self {
            Self::Int => Type::I32,
            Self::Text => Type::String,
            Self::Record(r) => Type::Record(r),
        }
    }
}

impl Type {
    pub(crate) fn linear(self) -> bool {
        matches!(
            self,
            Self::Task(_) | Self::Sender(_) | Self::Receiver(_) | Self::Sending(_)
        )
    }

    pub(crate) fn message(self) -> Option<Transfer> {
        match self {
            Self::Task(t) => Some(t),
            _ => self.transfer(),
        }
    }

    pub fn transfer(self) -> Option<Transfer> {
        match self {
            Self::I32 => Some(Transfer::Int),
            Self::String => Some(Transfer::Text),
            Self::Record(r) if r.transfer => Some(Transfer::Record(r)),
            _ => None,
        }
    }

    pub fn resource(self) -> Option<Resource> {
        match self {
            Self::Optional(t) => Some(Resource::Optional(t)),
            Self::Sequence(s) => Some(Resource::Sequence(s)),
            Self::Record(r) => Some(Resource::Record(r)),
            Self::Image => Some(Resource::Image),
            Self::Buffer => Some(Resource::Buffer),
            Self::String => Some(Resource::String),
            _ => None,
        }
    }

    pub(crate) fn is_map(self) -> bool {
        matches!(self, Self::Sequence(s) if s.keyed)
    }

    pub fn is_copy(self) -> bool {
        if let Self::Optional(t) = self {
            return t.base().is_copy();
        }
        matches!(
            self,
            Self::I32
                | Self::Element(_)
                | Self::Cell
                | Self::BufferCell
                | Self::Xt(_)
                | Self::Str
                | Self::Record(RecordType { copy: true, .. })
        )
    }
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Optional(t) => {
                for _ in 0..self.option_depth() {
                    f.write_str("?")?;
                }
                return write!(f, "{}", t.base());
            }
            Self::Shared(Resource::Optional(t)) => return write!(f, "&{}", Self::Optional(*t)),
            Self::Exclusive(Resource::Optional(t)) => {
                return write!(f, "&mut {}", Self::Optional(*t));
            }
            Self::Parameter(i) => return write!(f, "{}", char::from(b'T' + i)),
            Self::Sequence(s) => s.name(),
            Self::Shared(Resource::Sequence(s)) => return write!(f, "&{}", s.name()),
            Self::Exclusive(Resource::Sequence(s)) => return write!(f, "&mut {}", s.name()),
            Self::Record(r) => r.name(),
            Self::Shared(Resource::Record(r)) => return write!(f, "&{}", r.name()),
            Self::Exclusive(Resource::Record(r)) => return write!(f, "&mut {}", r.name()),
            Self::Element(element) => return write!(f, "{element:?}"),
            Self::I32 => "i32",
            Self::Cell => "Cell<i32>",
            Self::Xt(_) => "xt",
            Self::Sender(t) => return write!(f, "Sender<{}>", t.ty()),
            Self::Receiver(t) => return write!(f, "Receiver<{}>", t.ty()),
            Self::Sending(t) => return write!(f, "Sending<{}>", t.ty()),
            Self::Task(t) => return write!(f, "Task<{}>", t.ty()),
            Self::BufferCell => "Cell<Buffer>",
            Self::String => "String",
            Self::Str => "str",
            Self::Image => "Image",
            Self::Buffer => "Buffer",
            Self::Shared(Resource::Buffer) => "&Buffer",
            Self::Exclusive(Resource::Buffer) => "&mut Buffer",
            Self::Shared(Resource::String) => "&String",
            Self::Exclusive(Resource::String) => "&mut String",
            Self::Shared(Resource::Image) => "&Image",
            Self::Exclusive(Resource::Image) => "&mut Image",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token<'a> {
    Match {
        arms: Vec<MatchArm<'a>>,
        end: Span,
    },
    Integer(i32),
    Text(&'a str),
    Word(&'a str),
    Quote(&'a str),
    Fragment(Vec<Spanned<Token<'a>>>),
    /// The enclosing token carries the span of IF itself.
    If(Box<Conditional<'a>>),
    /// The enclosing span is BEGIN. A missing WHILE body means UNTIL.
    Loop(Box<Loop<'a>>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchArm<'a> {
    pub variant: Spanned<&'a str>,
    pub body: Vec<Spanned<Token<'a>>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant<'a> {
    pub name: &'a str,
    pub payload: Option<Type>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loop<'a> {
    pub test: Vec<Spanned<Token<'a>>>,
    pub while_body: Option<Spanned<Vec<Spanned<Token<'a>>>>>,
    pub end: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conditional<'a> {
    pub when_true: Vec<Spanned<Token<'a>>>,
    pub otherwise: Option<Span>,
    pub when_false: Vec<Spanned<Token<'a>>>,
    pub end: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Declaration {
    Constant(i32),
    Variable(i32),
    Buffer(i32),
}

#[derive(Debug, Clone)]
pub enum Parameter<'a> {
    Literal(i32),
    Staged(Vec<Spanned<Token<'a>>>),
}

#[derive(Debug, Clone)]
pub struct Capture<'a> {
    pub name: Spanned<&'a str>,
    pub code: Option<Effect>,
}

#[derive(Debug, Clone)]
pub struct Effect {
    pub inputs: Vec<Spanned<Type>>,
    pub output: Option<Spanned<Type>>,
}

#[derive(Debug, Clone)]
pub enum Form<'a> {
    Enum(Vec<Variant<'a>>),
    Sequence(Type),
    Record(Vec<&'a str>),
    Plain,
    Generic,
    Compiler,
    Template(Vec<Capture<'a>>),
    Computed(Spanned<Parameter<'a>>),
    Make {
        template: Spanned<&'a str>,
        argument: Spanned<Parameter<'a>>,
    },
}

#[derive(Debug, Clone)]
pub struct Definition<'a> {
    pub spec: Specification<'a>,
    pub form: Form<'a>,
    pub declaration: Option<Spanned<Declaration>>,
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

#[derive(Clone)]
pub(crate) struct Input<'a> {
    pub starts: Vec<usize>,
    pub goals: Vec<goals::Goal<'a>>,
    pub names: Namespaces,
    pub end: usize,
    pub laws: Vec<Definition<'a>>,
    pub tests: Vec<Test<'a>>,
    pub definitions: Vec<Definition<'a>>,
    pub expression: Vec<Spanned<Token<'a>>>,
}

impl Input<'_> {
    pub(crate) fn require_closed(&self) -> Result<(), Diagnostic> {
        if let Some(g) = self.goals.first() {
            return Err(Diagnostic::new(
                self.definitions[g.index].name.span.clone(),
                format!(
                    "open goal `{}`, run kforth solve FILE --goal {}",
                    g.path, g.path
                ),
            ));
        }
        Ok(())
    }
}
pub(crate) fn parse_input(source: &str, interactive: bool) -> Result<Input<'_>, Diagnostic> {
    parse_with_types(source, interactive, &[], &Namespaces::default())
}

pub(crate) fn parse_with_types<'a>(
    source: &'a str,
    interactive: bool,
    prior: &[(String, Type)],
    names: &Namespaces,
) -> Result<Input<'a>, Diagnostic> {
    let mut records = Records {
        names: names.resume(),
        types: prior.iter().cloned().collect(),
    };
    let mut end = 0;
    let mut parser = Parser { source, offset: 0 };
    let mut goals = Vec::new();
    let mut laws = Vec::new();
    let mut tests = Vec::new();
    let mut starts = Vec::new();
    let mut definitions = Vec::new();
    let mut expression = Vec::new();
    loop {
        let mut first = parser.next()?;
        if first.value.is_empty() {
            if records.names.inside() {
                return Err(Diagnostic::new(first.span, "expected `;module`"));
            }
            if definitions.is_empty() && laws.is_empty() && tests.is_empty() && !interactive {
                return Err(Diagnostic::new(first.span, "expected a word definition"));
            }
            return Ok(Input {
                starts,
                goals,
                names: records.names,
                end,
                definitions,
                tests,
                laws,
                expression,
            });
        }
        let inside = records.names.inside();
        if expression.is_empty() && records.names.directive(&mut parser, &first)? {
            end = parser.offset;
            continue;
        }
        if expression.is_empty() && first.value.eq_ignore_ascii_case("test:") {
            tests.push(parser.test(first.span, interactive)?);
            end = parser.offset;
            continue;
        }
        if expression.is_empty() && first.value.eq_ignore_ascii_case("law:") {
            laws.push(parser.definition(false, Form::Plain, &records, true, interactive)?);
            end = parser.offset;
            continue;
        }
        let item_start = first.span.start;
        let public = inside && first.value.eq_ignore_ascii_case("pub");
        if public {
            first = parser.next()?;
        }
        if inside && first.value.eq_ignore_ascii_case("export") {
            return Err(Diagnostic::new(
                first.span,
                "export a root wrapper, use pub inside a module",
            ));
        }
        let declaration = if !expression.is_empty() {
            None
        } else if first.value.eq_ignore_ascii_case("goal:") {
            let (goal, def) =
                parser.goal(first.span.clone(), &records, definitions.len(), interactive)?;
            goals.push(goal);
            Some(def)
        } else {
            parser.declaration(first.clone(), &mut records, interactive && !inside)?
        };
        if let Some(def) = declaration {
            if inside && def.name.value.eq_ignore_ascii_case("main") {
                return Err(Diagnostic::new(def.name.span, "main belongs in the root"));
            }
            records.names.declare(&def.name, public);
            end = def.end.end;
            starts.push(item_start);
            definitions.push(def);
        } else {
            // In `see IF` the second token is a name, not the start of a block.
            let inspecting = definitions.is_empty()
                && matches!(expression.as_slice(), [Spanned { value: Token::Word(cmd), .. }] if cmd.eq_ignore_ascii_case("see"));
            expression.push(if inspecting {
                Spanned {
                    value: Token::Word(first.value),
                    span: first.span,
                }
            } else {
                parser.instruction(first, 0)?
            });
        }
    }
}

struct Parser<'a> {
    source: &'a str,
    offset: usize,
}

impl<'a> Parser<'a> {
    fn declaration(
        &mut self,
        first: Spanned<&'a str>,
        records: &mut Records,
        interactive: bool,
    ) -> Result<Option<Definition<'a>>, Diagnostic> {
        if first.value.eq_ignore_ascii_case("generic:") {
            return Ok(Some(self.definition(
                false,
                Form::Generic,
                records,
                false,
                false,
            )?));
        }
        let keyed = first.value.eq_ignore_ascii_case("map:");
        if keyed || first.value.eq_ignore_ascii_case("sequence:") {
            return Ok(Some(self.sequence(records, keyed)?));
        }
        if first.value.eq_ignore_ascii_case("enum:") {
            return Ok(Some(self.enumeration(records)?));
        }
        if first.value.eq_ignore_ascii_case("record:") {
            return Ok(Some(self.record(records)?));
        }
        if first.value.eq_ignore_ascii_case("compiler:") {
            return Ok(Some(self.compiler_word(records)?));
        }
        if first.value.eq_ignore_ascii_case("define:") {
            return Ok(Some(self.definition(
                false,
                Form::Template(Vec::new()),
                records,
                false,
                false,
            )?));
        }
        if first.value == "[" {
            let mut body = Vec::new();
            let end = loop {
                let next = self.next()?;
                match next.value {
                    "]" => break next.span.end,
                    "{" => body.push(self.fragment(next.span.start)?),
                    "" => {
                        return Err(Diagnostic::new(
                            next.span,
                            "expected `]` after staged expression",
                        ));
                    }
                    "[" => {
                        return Err(Diagnostic::new(
                            next.span,
                            "nested staging is not supported",
                        ));
                    }
                    _ => body.push(self.instruction(next, 0)?),
                }
            };
            let keyword = self.next()?;
            let argument = Spanned {
                value: Parameter::Staged(body),
                span: first.span.start..end,
            };
            if keyword.value.eq_ignore_ascii_case("constant") {
                return Ok(Some(self.named(Form::Computed(argument))?));
            } else if keyword.value.eq_ignore_ascii_case("make") {
                return Ok(Some(self.make(argument)?));
            } else {
                return Err(Diagnostic::new(
                    keyword.span,
                    "expected `make` or `constant` after staged expression",
                ));
            }
        }
        if decimal(first.value) {
            let saved = self.offset;
            let keyword = self.next()?;
            let declaration: Option<fn(i32) -> Declaration> =
                match keyword.value.to_ascii_lowercase().as_str() {
                    "constant" => Some(Declaration::Constant),
                    "variable" => Some(Declaration::Variable),
                    "buffer:" => Some(Declaration::Buffer),
                    _ => None,
                };
            if keyword.value.eq_ignore_ascii_case("make") {
                let value = first.value.parse().map_err(|_| {
                    Diagnostic::new(first.span.clone(), "expected a signed 32-bit integer (i32)")
                })?;
                return Ok(Some(self.make(Spanned {
                    value: Parameter::Literal(value),
                    span: first.span,
                })?));
            }
            if let Some(make) = declaration {
                let number = first.value.parse().map_err(|_| {
                    Diagnostic::new(first.span.clone(), "expected a signed 32-bit integer (i32)")
                })?;
                let name = self.name()?;
                return Ok(Some(Definition {
                    spec: Default::default(),
                    form: Form::Plain,
                    declaration: Some(Spanned {
                        value: make(number),
                        span: first.span,
                    }),
                    exported: false,
                    end: name.span.clone(),
                    name,
                    inputs: Vec::new(),
                    output: None,
                    body: Vec::new(),
                }));
            }
            self.offset = saved;
        }
        let exported = first.value.eq_ignore_ascii_case("export");
        if exported {
            self.next()?.expect(":")?;
        } else if interactive && first.value != ":" {
            return Ok(None);
        } else {
            first.expect(":")?;
        }
        self.definition(exported, Form::Plain, records, false, interactive)
            .map(Some)
    }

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
        let delimiter = if rest.starts_with("r#\"") {
            Some(("r#\"", "\"#"))
        } else if rest.starts_with('"') {
            Some(("\"", "\""))
        } else {
            None
        };
        let len = if let Some((open, close)) = delimiter {
            let text = &rest[open.len()..];
            let stop = text
                .match_indices(['"', '\n', '\r'])
                .find(|(i, token)| *token != "\"" || text[*i..].starts_with(close))
                .map_or(text.len(), |(i, _)| i);
            if !text[stop..].starts_with(close) {
                return Err(Diagnostic::new(
                    start..start + open.len() + stop,
                    "unterminated string literal",
                ));
            }
            let end = open.len() + stop + close.len();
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
        if contracts::reserved(token.value) {
            return Err(Diagnostic::new(
                token.span,
                "misplaced law or contract clause",
            ));
        }
        if assertions::reserved(token.value) {
            return Err(Diagnostic::new(
                token.span,
                "unexpected test delimiter or reserved test word",
            ));
        }
        if token.value == "'" {
            let target = self.reference()?;
            return Ok(Spanned {
                value: Token::Quote(target.value),
                span: target.span,
            });
        }
        if token.value.eq_ignore_ascii_case("else") || token.value.eq_ignore_ascii_case("then") {
            return Err(Diagnostic::new(token.span, "control delimiter without IF"));
        }
        if loop_closer(token.value) {
            return Err(Diagnostic::new(token.span, "loop delimiter without BEGIN"));
        }
        let begin = token.value.eq_ignore_ascii_case("begin");
        // Existing programs can define and export an ordinary word called match.
        let matching = if token.value.eq_ignore_ascii_case("match") {
            let offset = self.offset;
            let next = self.next()?;
            self.offset = offset;
            next.value.eq_ignore_ascii_case("when")
        } else {
            false
        };
        if ["when", "endmatch"]
            .iter()
            .any(|s| token.value.eq_ignore_ascii_case(s))
        {
            return Err(Diagnostic::new(token.span, "match delimiter outside MATCH"));
        }
        if !matching && !begin && !token.value.eq_ignore_ascii_case("if") {
            return token.instruction();
        }
        if depth >= 32 {
            return Err(Diagnostic::new(
                token.span,
                "control nesting exceeds 32 levels",
            ));
        }
        if matching {
            let mut arms: Vec<MatchArm> = Vec::new();
            loop {
                let next = self.next()?;
                if next.value.eq_ignore_ascii_case("endmatch") && !arms.is_empty() {
                    return Ok(Spanned {
                        value: Token::Match {
                            arms,
                            end: next.span,
                        },
                        span: token.span,
                    });
                }
                if next.value.eq_ignore_ascii_case("when") {
                    if arms.len() >= 32 {
                        return Err(Diagnostic::new(next.span, "MATCH exceeds 32 arms"));
                    }
                    arms.push(MatchArm {
                        variant: self.reference()?,
                        body: vec![],
                    });
                } else if arms.is_empty() || matches!(next.value, "" | ";" | ":") {
                    return Err(Diagnostic::new(
                        next.span,
                        "expected WHEN or ENDMATCH in MATCH",
                    ));
                } else {
                    arms.last_mut()
                        .unwrap()
                        .body
                        .push(self.instruction(next, depth + 1)?);
                }
            }
        }
        if begin {
            return Ok(Spanned {
                span: token.span,
                value: Token::Loop(Box::new(self.loop_body(depth + 1)?)),
            });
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
            if matches!(next.value, "" | ";" | ":") || loop_closer(next.value) {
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

    fn loop_body(&mut self, depth: usize) -> Result<Loop<'a>, Diagnostic> {
        let mut test = Vec::new();
        let mut while_body = None;
        let end = loop {
            let next = self.next()?;
            if next.value.eq_ignore_ascii_case("while") {
                if while_body.is_some() {
                    return Err(Diagnostic::new(next.span, "duplicate WHILE in BEGIN"));
                }
                while_body = Some(Spanned {
                    span: next.span,
                    value: Vec::new(),
                });
                continue;
            }
            if (while_body.is_none() && next.value.eq_ignore_ascii_case("until"))
                || (while_body.is_some() && next.value.eq_ignore_ascii_case("repeat"))
            {
                break next.span;
            }
            if matches!(next.value, "" | ";" | ":")
                || loop_closer(next.value)
                || next.value.eq_ignore_ascii_case("else")
                || next.value.eq_ignore_ascii_case("then")
            {
                let message = if while_body.is_some() {
                    "expected `REPEAT` to close BEGIN … WHILE"
                } else {
                    "expected `WHILE` or `UNTIL` after BEGIN"
                };
                return Err(Diagnostic::new(next.span, message));
            }
            let part = match &mut while_body {
                Some(body) => &mut body.value,
                None => &mut test,
            };
            part.push(self.instruction(next, depth)?);
        };
        Ok(Loop {
            test,
            while_body,
            end,
        })
    }

    fn name(&mut self) -> Result<Spanned<&'a str>, Diagnostic> {
        let name = self.reference()?;
        if !identifier(name.value) {
            return Err(Diagnostic::new(name.span, "expected a local word name"));
        }
        Ok(name)
    }

    fn reference(&mut self) -> Result<Spanned<&'a str>, Diagnostic> {
        let name = self.next()?;
        if contracts::reserved(name.value) {
            return Err(Diagnostic::new(name.span, "reserved contract word"));
        }
        if assertions::reserved(name.value) {
            return Err(Diagnostic::new(name.span, "reserved test word name"));
        }
        if loop_closer(name.value)
            || ["if", "else", "then", "begin", "when", "endmatch", "enum:"]
                .iter()
                .any(|w| name.value.eq_ignore_ascii_case(w))
        {
            return Err(Diagnostic::new(name.span, "reserved control word name"));
        }
        if !reference(name.value) {
            return Err(Diagnostic::new(name.span, "expected a word name"));
        }
        Ok(name)
    }

    fn make(&mut self, argument: Spanned<Parameter<'a>>) -> Result<Definition<'a>, Diagnostic> {
        let template = self.reference()?;
        self.named(Form::Make { template, argument })
    }

    fn named(&mut self, form: Form<'a>) -> Result<Definition<'a>, Diagnostic> {
        let name = self.name()?;
        Ok(Definition {
            spec: Default::default(),
            form,
            declaration: None,
            exported: false,
            end: name.span.clone(),
            name,
            inputs: Vec::new(),
            output: None,
            body: Vec::new(),
        })
    }

    fn fragment(&mut self, start: usize) -> Result<Spanned<Token<'a>>, Diagnostic> {
        let mut body = Vec::new();
        loop {
            let next = self.next()?;
            match next.value {
                "}" => {
                    return Ok(Spanned {
                        value: Token::Fragment(body),
                        span: start..next.span.end,
                    });
                }
                "{" | "[" => {
                    return Err(Diagnostic::new(
                        next.span,
                        "nested quotation or staging is not supported",
                    ));
                }
                "" | "]" => return Err(Diagnostic::new(next.span, "expected `}` after quotation")),
                _ => body.push(self.instruction(next, 0)?),
            }
        }
    }

    fn captures(&mut self, records: &Records) -> Result<Vec<Capture<'a>>, Diagnostic> {
        let mut slots = Vec::new();
        let mut seen = std::collections::HashSet::new();
        loop {
            let saved = self.offset;
            let next = self.next()?;
            if next.value == ")" {
                if slots.is_empty() {
                    return Err(Diagnostic::new(next.span, "empty capture list"));
                }
                return Ok(slots);
            }
            self.offset = saved;
            let name = self.name()?;
            if !seen.insert(name.value.to_ascii_lowercase()) {
                return Err(Diagnostic::new(name.span, "duplicate capture name"));
            }
            let kind = self.next()?;
            let code = if kind.value.eq_ignore_ascii_case("code(") {
                Some(self.effect(records, false)?)
            } else if kind.value.eq_ignore_ascii_case("i32") {
                None
            } else {
                return Err(Diagnostic::new(
                    kind.span,
                    "expected i32 or code( effect ) capture",
                ));
            };
            slots.push(Capture { name, code });
        }
    }

    fn effect(&mut self, records: &Records, generic: bool) -> Result<Effect, Diagnostic> {
        let mut inputs = Vec::new();
        loop {
            let input = self.next()?;
            match input.value {
                "--" => break,
                ")" | "" => {
                    return Err(Diagnostic::new(input.span, "expected `--` in stack effect"));
                }
                _ => inputs.push(input.effect_type(records, generic)?),
            }
        }
        let output = self.next()?;
        let output = if output.value == ")" {
            None
        } else {
            let ty = output.effect_type(records, generic)?;
            self.next()?.expect(")")?;
            Some(ty)
        };
        Ok(Effect { inputs, output })
    }

    // A recipe emits only explicit integer literals, names and quoted targets.
    // No arbitrary control token can enter the straight-line expansion.
    fn compiler_word(&mut self, records: &Records) -> Result<Definition<'a>, Diagnostic> {
        let name = self.name()?;
        self.next_token(false)?.expect("(")?;
        let Effect { inputs, output } = self.effect(records, false)?;
        let mut body = Vec::new();
        let end = loop {
            let action = self.next()?;
            if action.value == ";" {
                if body.is_empty() {
                    return Err(Diagnostic::new(action.span, "empty compiler word"));
                }
                break action.span;
            }
            if action.value.eq_ignore_ascii_case("literal") {
                let number = self.next()?;
                if !decimal(number.value) {
                    return Err(Diagnostic::new(number.span, "literal requires an integer"));
                }
                body.push(number.instruction()?);
            } else if action.value.eq_ignore_ascii_case("postpone") {
                let target = self.reference()?;
                body.push(self.instruction(target, 0)?);
            } else {
                return Err(Diagnostic::new(
                    action.span,
                    "expected literal, postpone or ; in compiler word",
                ));
            }
        };
        Ok(Definition {
            spec: Default::default(),
            form: Form::Compiler,
            name,
            inputs,
            output,
            body,
            end,
            declaration: None,
            exported: false,
        })
    }

    fn definition(
        &mut self,
        exported: bool,
        mut form: Form<'a>,
        records: &Records,
        law: bool,
        interactive: bool,
    ) -> Result<Definition<'a>, Diagnostic> {
        let name = self.name()?;
        let mut open = self.next_token(false)?;
        if let Form::Template(ref mut captures) = form {
            let slots = if open.value.eq_ignore_ascii_case("captures(") {
                let slots = self.captures(records)?;
                open = self.next_token(false)?;
                slots
            } else {
                Vec::new()
            };
            *captures = slots;
        }
        open.expect("(")?;
        let mut spec = Specification::default();
        let Effect { inputs, output } = if matches!(form, Form::Plain) {
            let effect = self.typed_effect(records, &mut spec)?;
            self.clauses(&mut spec, law, interactive)?;
            effect
        } else {
            self.effect(records, matches!(form, Form::Generic))?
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
            spec,
            form,
            declaration: None,
            exported,
            name,
            inputs,
            output,
            body,
            end,
        })
    }
}

/// Validate a single manifest token with the same rules as `module:` and `use:`.
pub(crate) fn valid_module_name(source: &str) -> bool {
    Parser { source, offset: 0 }
        .module_name()
        .is_ok_and(|name| name.value == source)
}

fn loop_closer(word: &str) -> bool {
    ["while", "repeat", "until"]
        .iter()
        .any(|w| word.eq_ignore_ascii_case(w))
}

fn decimal(text: &str) -> bool {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

fn reference(text: &str) -> bool {
    identifier(text)
        || text
            .split_once("::")
            .is_some_and(|(m, n)| identifier(m) && identifier(n))
}

pub(crate) fn identifier(text: &str) -> bool {
    !text.is_empty()
        && text != "--"
        && !decimal(text)
        && text
            .bytes()
            .all(|b| b.is_ascii_graphic() && !b":;()\"\\".contains(&b))
}

pub(crate) fn literal(text: &str) -> Option<&str> {
    if let Some(raw) = text.strip_prefix("r#\"") {
        raw.strip_suffix("\"#")
    } else {
        text.strip_prefix('"')?.strip_suffix('"')
    }
}

impl<'a> Spanned<&'a str> {
    fn expect(self, token: &str) -> Result<(), Diagnostic> {
        if self.value != token {
            return Err(Diagnostic::new(self.span, format!("expected `{token}`")));
        }
        Ok(())
    }

    fn effect_type(self, records: &Records, generic: bool) -> Result<Spanned<Type>, Diagnostic> {
        let name = self.value.trim_start_matches('?');
        let depth = self.value.len() - name.len();
        let base = if let Some(ty) = Type::builtin_type(name) {
            ty
        } else if generic && let Some(i) = Type::parameter_index(name) {
            Type::Parameter(i)
        } else {
            let key = records.names.key(name, &self.span)?;
            *records.types.get(&key).ok_or_else(|| {
                Diagnostic::new(
                    self.span.clone(),
                    "expected type `i32`, `String`, `Image`, `Buffer` or an earlier record or enum",
                )
            })?
        };
        let value = base.with_options(depth).ok_or_else(|| {
            Diagnostic::new(
                self.span.clone(),
                "unsupported option payload or layout exceeds 64 values",
            )
        })?;
        Ok(Spanned {
            value,
            span: self.span,
        })
    }

    fn ty(self, records: &Records) -> Result<Spanned<Type>, Diagnostic> {
        self.effect_type(records, false)
    }

    fn instruction(self) -> Result<Spanned<Token<'a>>, Diagnostic> {
        let text = self.value;
        let value = match text {
            _ if reference(text) => Token::Word(text),
            _ if let Some(value) = literal(text) => Token::Text(value),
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

// A cursor following whitespace may still be inside a comment or literal.
// Ask the language scanner whether a fresh word here would be a token.
pub(crate) fn word_gap(prefix: &str) -> bool {
    if !prefix.is_empty() && !prefix.ends_with(char::is_whitespace) {
        return false;
    }
    let input = format!("{prefix}x");
    let mut parser = Parser {
        source: &input,
        offset: 0,
    };
    while let Ok(token) = parser.next() {
        if token.value.is_empty() {
            break;
        }
        if token.span.start == prefix.len() {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests;
