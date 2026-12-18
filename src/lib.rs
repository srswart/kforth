//! The kforth compiler frontend.

pub mod backend;
pub mod bindings;
pub mod checker;
pub mod repl;
pub mod syntax;

/// Byte offsets in the original UTF-8 source, with an exclusive end.
pub type Span = std::ops::Range<usize>;

#[derive(Debug)]
pub struct Diagnostic {
    pub span: Span,
    pub message: String,
    /// Where a conflicting loan began, if this is a borrow error.
    pub borrow_span: Option<Span>,
}

impl Diagnostic {
    fn new(span: Span, message: impl Into<String>) -> Self {
        Self {
            span,
            message: message.into(),
            borrow_span: None,
        }
    }
}

/// Parse and verify a complete source file without invoking Cargo or performing I/O.
///
/// ```
/// let module = kforth::check(": square ( i32 -- i32 ) dup * ;").unwrap();
/// assert_eq!(module.words()[0].name, "square");
/// assert!(kforth::check(": broken ( -- i32 ) 1 + ;").is_err());
/// ```
pub fn check(source: &str) -> Result<checker::CheckedModule<'_>, Diagnostic> {
    checker::lower(syntax::parse(source)?)
}

mod runtime;

impl Diagnostic {
    pub fn render(self, path: &str, source: &str) -> String {
        let (line, column) = coordinates(source, self.span.start);
        let token = &source[self.span];
        let location = if token.is_empty() {
            "end of file".into()
        } else {
            format!("`{token}`")
        };
        let mut message = format!(
            "{}:{line}:{column}: error at {location}: {}",
            path, self.message
        );
        if let Some(site) = self.borrow_span {
            let (line, column) = coordinates(source, site.start);
            let kind = if source[site].eq_ignore_ascii_case("&mut") {
                "exclusive"
            } else {
                "shared"
            };
            message.push_str(&format!(
                "\n{}:{line}:{column}: note: {kind} borrow starts here",
                path
            ));
        }
        message
    }
}

fn coordinates(source: &str, offset: usize) -> (usize, usize) {
    let prefix = &source[..offset];
    let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
    let column = prefix.rsplit('\n').next().unwrap().chars().count() + 1;
    (line, column)
}
