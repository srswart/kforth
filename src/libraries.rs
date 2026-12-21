//! Resolve an explicit set of source files without filesystem or network access.
use crate::{
    Diagnostic, Span,
    syntax::{self, Spanned},
};
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashSet},
    ops::Deref,
};

/// Get an opt-in module from this kforth build. Pass it alongside other library
/// sources to `assemble` or `Session::run_with_libraries`. Selection never imports it.
pub fn standard_module(name: &str) -> Option<&'static str> {
    if name.eq_ignore_ascii_case("numeric") {
        Some(include_str!("../stdlib/numeric.kf"))
    } else if name.eq_ignore_ascii_case("maps") {
        Some(include_str!("../stdlib/maps.kf"))
    } else if name.eq_ignore_ascii_case("sequences") {
        Some(include_str!("../stdlib/sequences.kf"))
    } else if name.eq_ignore_ascii_case("text") {
        Some(include_str!("../stdlib/text.kf"))
    } else if name.eq_ignore_ascii_case("bytes") {
        Some(include_str!("../stdlib/bytes.kf"))
    } else {
        None
    }
}

#[derive(Debug, PartialEq)]
pub struct Source<'a> {
    text: Cow<'a, str>,
    // Start byte and declared module name in the combined source.
    parts: Vec<(usize, &'a str)>,
}

impl Deref for Source<'_> {
    type Target = str;
    fn deref(&self) -> &str {
        &self.text
    }
}

impl Source<'_> {
    pub(crate) fn part(&self, offset: usize) -> (usize, &str) {
        let i = self.parts.partition_point(|(start, _)| *start <= offset);
        self.parts[i - 1]
    }

    /// Retain the original line and column even for a note in another module.
    pub fn render(&self, error: Diagnostic, root: &str) -> String {
        error.render_at(self, |offset| {
            let (start, name) = self.part(offset);
            let (line, col) = crate::coordinates(&self[start..], offset - start);
            let file = if name.is_empty() { root } else { name };
            format!("{file}:{line}:{col}")
        })
    }
}

/// File zero is the root. Libraries retain their one-based attachment index.
#[derive(Debug)]
pub struct Site {
    pub file: usize,
    pub span: Span,
    pub line: usize,
    pub column: usize,
}

impl Site {
    fn new(file: usize, text: &str, span: Span) -> Self {
        let (line, column) = crate::coordinates(text, span.start);
        Self {
            file,
            span,
            line,
            column,
        }
    }
}

#[derive(Debug)]
pub struct ProjectError {
    pub site: Site,
    pub message: String,
}

#[derive(Debug)]
pub struct Project<'a> {
    pub source: Source<'a>,
    pub modules: Vec<&'a str>,
}

impl Project<'_> {
    /// Convert a checked span in dependency order to a span in one original file.
    pub fn locate(&self, span: &Span) -> Site {
        let (file, start) = self.file_start(span.start);
        Site::new(
            file,
            &self.source[start..],
            span.start - start..span.end - start,
        )
    }

    /// Combined byte starts paired with original file indices, in link order.
    pub(crate) fn layout(&self) -> Vec<(usize, usize)> {
        let ids: BTreeMap<_, _> = self
            .modules
            .iter()
            .enumerate()
            .map(|(i, &name)| (name, i + 1))
            .collect();
        self.source
            .parts
            .iter()
            .map(|&(start, name)| (start, if name.is_empty() { 0 } else { ids[name] }))
            .collect()
    }

    // The order in the linked text can differ from the attachment order.
    fn file_start(&self, offset: usize) -> (usize, usize) {
        let (start, name) = self.source.part(offset);
        let file = if name.is_empty() {
            0
        } else {
            self.modules.iter().position(|m| *m == name).unwrap() + 1
        };
        (file, start)
    }
}

pub(crate) fn module_key(name: &str) -> String {
    name.to_ascii_lowercase()
}

struct Module<'a> {
    file: usize,
    name: &'a str,
    source: &'a str,
    imports: Vec<Spanned<&'a str>>,
}

/// Check every supplied library, including unused ones. Sorting roots by
/// folded name makes file-picker order irrelevant. The explicit DFS stack
/// also supplies the path for missing dependencies and cycles.
pub fn assemble<'a>(root: &'a str, libraries: &[&'a str]) -> Result<Source<'a>, String> {
    assemble_project(root, libraries)
        .map(|project| project.source)
        .map_err(|error| error.message)
}

/// Assemble as for the CLI, retaining file identities for editor diagnostics.
pub fn assemble_project<'a>(
    root: &'a str,
    libraries: &[&'a str],
) -> Result<Project<'a>, ProjectError> {
    let mut modules = BTreeMap::new();
    let mut names = Vec::with_capacity(libraries.len());
    for (i, &source) in libraries.iter().enumerate() {
        let file = i + 1;
        let header = syntax::library_header(source).map_err(|e| ProjectError {
            site: Site::new(file, source, e.span.clone()),
            message: e.render(&format!("library {file}"), source),
        })?;
        let name = header.name.value;
        names.push(name);
        let module = Module {
            file,
            name,
            source,
            imports: header.imports,
        };
        if let Some(previous) = modules.insert(module_key(name), module) {
            return Err(ProjectError {
                site: Site::new(file, source, header.name.span),
                message: format!("duplicate module: {} and {name}", previous.name),
            });
        }
    }

    let mut output = String::new();
    let mut parts = Vec::new();
    let mut done = HashSet::new();
    let mut visiting = HashSet::new();
    for m in modules.values() {
        if done.contains(m.name) {
            continue;
        }
        let mut stack = vec![(m, 0)];
        visiting.insert(m.name);
        while let Some(&(current, next)) = stack.last() {
            if let Some(import) = current.imports.get(next) {
                let name = import.value;
                stack.last_mut().unwrap().1 += 1;
                let error = |reason: &str, end: &str| {
                    let path = stack
                        .iter()
                        .map(|(m, _)| m.name)
                        .chain([end])
                        .collect::<Vec<_>>()
                        .join(" -> ");
                    ProjectError {
                        site: Site::new(current.file, current.source, import.span.clone()),
                        message: format!("{reason}: {path}"),
                    }
                };
                let Some(child) = modules.get(&module_key(name)) else {
                    return Err(error("missing module", name));
                };
                if done.contains(child.name) {
                    continue;
                }
                if !visiting.insert(child.name) {
                    return Err(error("import cycle", child.name));
                }
                stack.push((child, 0));
            } else {
                stack.pop();
                visiting.remove(current.name);
                done.insert(current.name);
                parts.push((output.len(), current.name));
                output.push_str(current.source);
                output.push('\n');
            }
        }
    }
    parts.push((output.len(), ""));
    let text = if output.is_empty() {
        Cow::Borrowed(root)
    } else {
        output.push_str(root);
        Cow::Owned(output)
    };
    Ok(Project {
        source: Source { text, parts },
        modules: names,
    })
}
