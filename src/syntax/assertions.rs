//! Test names live outside the executable dictionary.
use super::*;

#[derive(Debug, Clone)]
pub(crate) struct Test<'a> {
    pub name: Spanned<&'a str>,
    pub cases: Vec<Assertion<'a>>,
}

#[derive(Debug, Clone)]
pub(crate) struct Assertion<'a> {
    pub span: Span,
    pub arrow: Span,
    pub actual: Vec<Spanned<Token<'a>>>,
    /// None denotes an expected trap. Some([]) expects a successful empty stack.
    pub expected: Option<Vec<Spanned<Token<'a>>>>,
}

pub(super) fn reserved(text: &str) -> bool {
    ["T{", "->", "}T", "trap", "test:"]
        .iter()
        .any(|s| text.eq_ignore_ascii_case(s))
}

impl<'a> Parser<'a> {
    fn test_token(
        &mut self,
        opener: &Span,
        interactive: bool,
    ) -> Result<Spanned<&'a str>, Diagnostic> {
        let token = self.next()?;
        if token.value.is_empty() {
            let span = if interactive {
                token.span
            } else {
                opener.clone()
            };
            return Err(Diagnostic::new(span, "unclosed test or assertion"));
        }
        Ok(token)
    }

    pub(super) fn test(&mut self, start: Span, interactive: bool) -> Result<Test<'a>, Diagnostic> {
        let name = self.name()?;
        let mut cases = Vec::new();
        loop {
            let open = self.test_token(&start, interactive)?;
            if open.value == ";" && !cases.is_empty() {
                return Ok(Test { name, cases });
            }
            cases.push(self.assertion(open, interactive)?);
        }
    }

    pub(super) fn assertion(
        &mut self,
        open: Spanned<&'a str>,
        interactive: bool,
    ) -> Result<Assertion<'a>, Diagnostic> {
        if !open.value.eq_ignore_ascii_case("T{") {
            return Err(Diagnostic::new(
                open.span,
                "expected `T{` to start an assertion",
            ));
        }
        let mut actual = Vec::new();
        let arrow = loop {
            let token = self.test_token(&open.span, interactive)?;
            if token.value == "->" {
                break token.span;
            }
            actual.push(self.instruction(token, 0)?);
        };
        let mut expected = Some(Vec::new());
        let end = loop {
            let token = self.test_token(&open.span, interactive)?;
            if token.value.eq_ignore_ascii_case("}T") {
                break token.span.end;
            }
            let Some(values) = &mut expected else {
                return Err(Diagnostic::new(
                    token.span,
                    "expected `}T` immediately after `trap`",
                ));
            };
            if token.value.eq_ignore_ascii_case("trap") && values.is_empty() {
                expected = None;
            } else {
                values.push(self.instruction(token, 0)?);
            }
        };
        Ok(Assertion {
            span: open.span.start..end,
            arrow,
            actual,
            expected,
        })
    }
}
