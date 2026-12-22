//! The kforth compiler frontend.

pub mod backend;
pub mod bindings;
pub mod checker;
pub mod libraries;
pub mod optimizer;
pub mod packages;
pub mod repl;
pub mod syntax;
pub mod tooling;

/// Byte offsets in the original UTF-8 source, with an exclusive end.
pub type Span = std::ops::Range<usize>;

#[derive(Debug)]
pub struct Diagnostic {
    pub span: Span,
    pub message: String,
    pub call_span: Option<Span>,
    /// Where a conflicting loan began, if this is a borrow error.
    pub borrow_span: Option<Span>,
    /// Name being generated when a staged computation failed.
    pub expansion_span: Option<Span>,
}

impl Diagnostic {
    fn new(span: Span, message: impl Into<String>) -> Self {
        Self {
            span,
            message: message.into(),
            call_span: None,
            borrow_span: None,
            expansion_span: None,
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
    checker::lower(syntax::parse_input(source, false)?)
}

mod runtime;
pub use runtime::assertions::{DEFAULT_SEED, Observation, TestReport};
pub use runtime::debug;
#[cfg(target_arch = "wasm32")]
pub use runtime::remote;

impl Diagnostic {
    pub fn render(self, path: &str, source: &str) -> String {
        self.render_input(path, source, 0)
    }

    pub(crate) fn render_input(self, path: &str, source: &str, prefix: usize) -> String {
        let location_at = |offset| {
            let (file, start) = if offset < prefix {
                ("dictionary", 0)
            } else {
                (path, prefix)
            };
            let (line, column) = coordinates(&source[start..], offset - start);
            format!("{file}:{line}:{column}")
        };
        self.render_at(source, location_at)
    }

    fn render_at(self, source: &str, location_at: impl Fn(usize) -> String) -> String {
        let site = location_at(self.span.start);
        let token = &source[self.span];
        let location = if token.is_empty() {
            "end of file".into()
        } else {
            format!("`{token}`")
        };
        let mut message = format!("{site}: error at {location}: {}", self.message);
        if let Some(site) = self.call_span {
            message.push_str(&format!("\n{}: note: called here", location_at(site.start)));
        }
        if let Some(site) = self.borrow_span {
            let at = location_at(site.start);
            let kind = if source[site].eq_ignore_ascii_case("&mut") {
                "exclusive"
            } else {
                "shared"
            };
            message.push_str(&format!("\n{at}: note: {kind} borrow starts here"));
        }
        if let Some(name) = self.expansion_span {
            let at = location_at(name.start);
            message.push_str(&format!(
                "\n{at}: note: while generating `{}`",
                &source[name]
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
pub mod synth;
