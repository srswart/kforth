//! The kforth compiler frontend.

pub mod backend;
pub mod checker;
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
