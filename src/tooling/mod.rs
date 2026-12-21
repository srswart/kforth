//! In-memory compiler services for editors. Hosts supply file identities and text.
#[cfg(not(target_arch = "wasm32"))]
pub mod dap;
#[cfg(not(target_arch = "wasm32"))]
pub mod lsp;
mod navigation;
#[cfg(not(target_arch = "wasm32"))]
mod wire;
pub use navigation::{Completion, Hover};
mod position;
pub use position::{Encoding, Position};

use crate::{Span, checker::navigation::Index, libraries, packages, syntax};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
    sync::{Arc, OnceLock},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub file: String,
    /// The open document version, or None for the supplied disk contents.
    pub version: Option<i32>,
    pub span: Span,
    pub range: Range<Position>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub root: String,
    pub message: String,
    pub primary: Location,
    pub borrow: Option<Location>,
    pub expansion: Option<Location>,
    pub call: Option<Location>,
}

#[derive(Debug)]
pub struct Checked {
    pub revision: u64,
    /// The first compiler error per failing root, in root identity order.
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Default)]
struct Document {
    disk: Option<Arc<str>>,
    open: Option<(i32, Arc<str>)>,
}

impl Document {
    fn version(&self) -> Option<i32> {
        self.open.as_ref().map(|(version, _)| *version)
    }

    fn text(&self) -> Option<&str> {
        self.open
            .as_ref()
            .map(|(_, text)| &**text)
            .or(self.disk.as_deref())
    }
}

// The overlay can be invalid kforth. Select the first changed character
// before parsing, keeping both bytes of a CRLF in the same selection.
fn first_change(text: &str, pinned: &str) -> Span {
    let mut expected = pinned.chars();
    for (start, c) in text.char_indices() {
        if expected.next() != Some(c) {
            let end = start + c.len_utf8();
            return match c {
                '\r' if text[end..].starts_with('\n') => start..end + 1,
                '\n' if text[..start].ends_with('\r') => start - 1..end,
                _ => start..end,
            };
        }
    }
    text.len()..text.len()
}

// Editor-provided identities only. Never open a path inferred from a URI.
fn solution_id(file: &str) -> String {
    file.rsplit_once('/').map_or_else(
        || crate::synth::FILE.into(),
        |(dir, _)| format!("{dir}/{}", crate::synth::FILE),
    )
}

#[derive(Default)]
struct Analysis {
    origins: BTreeMap<usize, (Location, String)>,
    error: Option<Diagnostic>,
    index: Option<Index>,
    layout: Vec<(usize, usize)>,
}

impl Analysis {
    fn failed(error: Diagnostic) -> Self {
        Self {
            error: Some(error),
            ..Self::default()
        }
    }
}

#[derive(Clone, Default)]
struct Root {
    // Each attachment has a host identity and, for locked projects, exact pinned text.
    libraries: Vec<(String, Option<Arc<str>>)>,
    hidden: BTreeSet<String>,
    checked: Arc<OnceLock<Analysis>>,
}

impl Root {
    // Recover declarations only. Keep the real diagnostic and never lower synthetic text.
    fn recover_index(&self, source: &str, start: usize, error: &Span) -> Option<Index> {
        let mut text;
        let partial = error.start < source.len();
        if partial {
            let token = &source[error.clone()];
            let module = token
                .strip_suffix("::")
                .or_else(|| token.strip_suffix(':'))?;
            if !syntax::valid_module_name(module) {
                return None;
            }
            // A dangling qualifier is not a word yet. Preserve every later byte offset.
            text = source.to_owned();
            text.replace_range(error.clone(), &" ".repeat(token.len()));
        } else {
            text = format!("{source} ;");
        }
        let input = match syntax::parse_input(&text, false) {
            Ok(input) => input,
            Err(e) if partial && e.span.start == text.len() => {
                text.push_str(" ;");
                syntax::parse_input(&text, false).ok()?
            }
            Err(_) => return None,
        };
        packages::check_imports(&self.hidden, &input.names, start).ok()?;
        let mut index = Index::declared(&input).ok()?;
        if partial {
            index.incomplete(error.clone());
        }
        Some(index)
    }

    fn file<'a>(&'a self, caller: &'a str, index: usize) -> &'a str {
        if index == 0 {
            caller
        } else {
            &self.libraries[index - 1].0
        }
    }
}

#[derive(Clone, Default)]
struct State {
    revision: u64,
    encoding: Encoding,
    documents: BTreeMap<String, Document>,
    roots: BTreeMap<String, Root>,
}

/// A host supplies stable file identities, for example full document URIs.
/// Use the same identity for a shared dependency in every caller.
pub struct Workspace(Arc<State>);

/// A check can run on another thread while the host continues editing.
#[derive(Clone)]
pub struct Snapshot(Arc<State>);

/// Pending diagnostics must pass the originating workspace's revision check.
pub struct Report {
    source: Arc<State>,
    diagnostics: Vec<Diagnostic>,
}

impl Workspace {
    pub fn new(encoding: Encoding) -> Self {
        Self(Arc::new(State {
            encoding,
            ..State::default()
        }))
    }

    fn change(&mut self) -> &mut State {
        let state = Arc::make_mut(&mut self.0);
        state.revision += 1;
        state
    }

    fn change_file(&mut self, file: &str) -> &mut Document {
        let state = self.change();
        for (caller, root) in &mut state.roots {
            if caller == file
                || solution_id(caller) == file
                || root.libraries.iter().any(|(id, _)| id == file)
            {
                root.checked = Arc::default();
            }
        }
        state.documents.entry(file.to_owned()).or_default()
    }

    /// Replace the backing text. Open buffers continue to take precedence.
    pub fn set_disk(&mut self, file: &str, text: &str) {
        self.change_file(file).disk = Some(text.into());
    }

    /// Supply an entire unsaved buffer. Ignore obsolete versions until close.
    pub fn edit(&mut self, file: &str, version: i32, text: &str) -> bool {
        if let Some(current) = self.0.documents.get(file).and_then(Document::version)
            && version <= current
        {
            return false;
        }
        self.change_file(file).open = Some((version, text.into()));
        true
    }

    pub fn close(&mut self, file: &str) {
        if self.0.documents.get(file).is_some_and(|d| d.open.is_some()) {
            let doc = self.change_file(file);
            doc.open = None;
            if doc.disk.is_none() {
                Arc::make_mut(&mut self.0).documents.remove(file);
            }
        }
    }

    /// Register a caller and its complete attachment list, including transitive imports.
    pub fn set_root(&mut self, file: &str, libraries: &[&str]) {
        let root = Root {
            libraries: libraries.iter().map(|id| (id.to_string(), None)).collect(),
            ..Root::default()
        };
        self.change().roots.insert(file.into(), root);
    }

    /// Bind a verified selection to editor files without consulting disk.
    /// The host maps each package name and module path to a distinct identity.
    /// An existing disk copy or overlay must match the pin before checking.
    pub fn set_locked_root(
        &mut self,
        file: &str,
        selection: &packages::Resolution,
        mut identify: impl FnMut(&str, &str) -> String,
    ) -> Result<(), String> {
        let mut root = Root {
            hidden: selection.hidden.clone(),
            ..Root::default()
        };
        let mut ids = BTreeSet::new();
        for package in selection.packages() {
            let manifest = &package.manifest;
            for (module, text) in manifest.modules.iter().zip(&package.sources) {
                let id = identify(&manifest.name, &module.path);
                if id == file || !ids.insert(id.clone()) {
                    return Err(format!("duplicate locked file identity: {id}"));
                }
                root.libraries.push((id, Some(Arc::from(text.as_str()))));
            }
        }
        for (id, pin) in &root.libraries {
            if self.0.documents.get(id).is_none_or(|d| d.disk.is_none()) {
                self.change_file(id).disk = pin.clone();
            }
        }
        self.change().roots.insert(file.into(), root);
        Ok(())
    }

    pub fn remove_root(&mut self, file: &str) {
        self.change().roots.remove(file);
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot(self.0.clone())
    }

    /// None discards an obsolete or foreign result. An accepted empty set clears errors.
    pub fn accept(&self, report: Report) -> Option<Checked> {
        Arc::ptr_eq(&self.0, &report.source).then_some(Checked {
            revision: self.0.revision,
            diagnostics: report.diagnostics,
        })
    }
}

impl Snapshot {
    pub fn revision(&self) -> u64 {
        self.0.revision
    }

    pub fn text(&self, file: &str) -> Option<&str> {
        self.0.documents.get(file)?.text()
    }

    /// Parse and check complete affected projects. Never invoke the program or a backend.
    pub fn check(&self) -> Report {
        self.check_until(|| false).unwrap()
    }

    // A single root check is atomic. A cancelled worker can skip all remaining callers.
    fn check_until(&self, cancelled: impl Fn() -> bool) -> Option<Report> {
        let mut diagnostics = Vec::new();
        for (file, root) in &self.0.roots {
            if cancelled() {
                return None;
            }
            if let Some(error) = &self.checked(file, root).error {
                diagnostics.push(error.clone());
            }
        }
        Some(Report {
            source: self.0.clone(),
            diagnostics,
        })
    }

    fn checked<'a>(&self, file: &str, root: &'a Root) -> &'a Analysis {
        root.checked.get_or_init(|| self.check_root(file, root))
    }

    fn location(&self, file: &str, span: Span) -> Location {
        let doc = self.0.documents.get(file);
        let text = self.text(file).unwrap_or_default();
        let at = |byte| {
            self.0
                .encoding
                .position(text, byte)
                .expect("compiler token boundary")
        };
        Location {
            file: file.into(),
            version: doc.and_then(Document::version),
            range: at(span.start)..at(span.end),
            span,
        }
    }

    fn check_root(&self, file: &str, root: &Root) -> Analysis {
        let error = |primary, message| {
            Analysis::failed(Diagnostic {
                root: file.into(),
                message,
                primary,
                borrow: None,
                expansion: None,
                call: None,
            })
        };
        let missing = |id| error(self.location(id, 0..0), format!("missing source: {id}"));
        let Some(caller) = self.text(file) else {
            return missing(file);
        };
        let mut libraries = Vec::new();
        for (id, pin) in &root.libraries {
            let Some(text) = self.text(id) else {
                return missing(id);
            };
            if let Some(expected) = pin.as_deref()
                && expected != text
            {
                return error(
                    self.location(id, first_change(text, expected)),
                    "source differs from locked library".into(),
                );
            }
            libraries.push(text);
        }
        let locate = |site: libraries::Site| self.location(root.file(file, site.file), site.span);
        let project = match libraries::assemble_project(caller, &libraries) {
            Ok(project) => project,
            Err(e) => return error(locate(e.site), e.message),
        };
        let source = &project.source;
        let start = source.len() - caller.len();
        let mut index = None;
        let mut origins = BTreeMap::new();
        let result = syntax::parse_input(source, false).and_then(|input| {
            packages::check_imports(&root.hidden, &input.names, start)?;
            let symbols = index.insert(Index::declared(&input)?);
            if input.goals.is_empty() {
                symbols.checked(&crate::checker::lower(input)?);
            } else {
                let lock = solution_id(file);
                let text = self.text(&lock);
                let solutions = crate::synth::Solutions::open(source, text)?;
                let module = crate::checker::lower(solutions.static_input(source)?)?;
                symbols.checked(&module);
                // Canonical line order equals the order of the validated lock map.
                let mut offset = 0;
                let mut lines = text.unwrap_or_default().split_inclusive('\n');
                if let Some(header) = lines.next() {
                    offset += header.len();
                }
                for ((name, detail), line) in solutions.origins().zip(lines) {
                    if let Some(g) = input.goals.iter().find(|g| g.path == name) {
                        let at = input.definitions[g.index].name.span.start;
                        let body = offset + line.find("\"body\":").unwrap() + 7;
                        let end = offset + line.find(",\"hash\":").unwrap();
                        origins.insert(at, (self.location(&lock, body..end), detail));
                    }
                    offset += line.len();
                }
            }
            Ok(())
        });
        let error = result.err().map(|e| {
            if index.is_none() {
                index = root.recover_index(source, start, &e.span);
            }
            let site = |span: Span| locate(project.locate(&span));
            Diagnostic {
                root: file.into(),
                message: e.message,
                primary: site(e.span),
                borrow: e.borrow_span.map(site),
                expansion: e.expansion_span.map(site),
                call: e.call_span.map(site),
            }
        });
        Analysis {
            origins,
            error,
            index,
            layout: project.layout(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_differences_respect_character_and_crlf_boundaries() {
        assert_eq!(first_change("é", "ê"), 0..2);
        assert_eq!(first_change("a\r\n", "a\rb"), 1..3);
        assert_eq!(first_change("a\r\n", "a\n"), 1..3);
    }

    #[test]
    fn dependent_checks_match_fresh_results_and_other_checks_remain_shared() {
        let mut ws = Workspace::new(Encoding::Utf16);
        ws.set_disk("app", "use: A : main ( -- i32 ) n ;");
        ws.set_disk("unused", ": twice ( i32 -- i32 ) 2 * ;");
        ws.set_root("app", &["a", "b"]);
        ws.set_root("unused", &[]);
        ws.set_disk("a", "module: A use: B pub : n ( -- i32 ) one ; ;module");
        ws.set_disk("b", "module: B pub : one ( -- i32 ) 1 ; ;module");
        let original = ws.snapshot();
        assert!(ws.accept(original.check()).unwrap().diagnostics.is_empty());
        for (version, change) in [
            (1, "module: B ;module"),
            (2, "module: B pub : one ( -- i32 ) 1 + ; ;module"),
            (3, "module: B pub : one ( -- i32 ) 1 + ; ;module"),
            (4, "module: B pub : one ( -- i32 ) 2 ; ;module"),
        ] {
            ws.edit("b", version, change);
            let current = ws.snapshot();
            assert!(Arc::ptr_eq(
                &original.0.roots["unused"].checked,
                &current.0.roots["unused"].checked
            ));
            let checked = ws.accept(current.check()).unwrap();
            let fresh = current.check_root("app", &current.0.roots["app"]).error;
            assert_eq!(checked.diagnostics, fresh.into_iter().collect::<Vec<_>>());
            assert_eq!(checked.diagnostics.is_empty(), version == 4);
        }
    }
}
