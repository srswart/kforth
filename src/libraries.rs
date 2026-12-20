//! Resolve an explicit set of source files without filesystem or network access.
use crate::{
    Diagnostic,
    syntax::{self, Spanned},
};
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashSet},
    ops::Deref,
};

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
    fn part(&self, offset: usize) -> (usize, &str) {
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

struct Module<'a> {
    name: &'a str,
    source: &'a str,
    imports: Vec<Spanned<&'a str>>,
}

/// Check every supplied library, including unused ones. Sorting roots by
/// folded name makes file-picker order irrelevant. The explicit DFS stack
/// also supplies the path for missing dependencies and cycles.
pub fn assemble<'a>(root: &'a str, libraries: &[&'a str]) -> Result<Source<'a>, String> {
    let mut modules = BTreeMap::new();
    for (i, &source) in libraries.iter().enumerate() {
        let header = syntax::library_header(source)
            .map_err(|e| e.render(&format!("library {}", i + 1), source))?;
        let name = header.name.value;
        let module = Module {
            name,
            source,
            imports: header.imports,
        };
        if let Some(previous) = modules.insert(name.to_ascii_lowercase(), module) {
            return Err(format!("duplicate module: {} and {name}", previous.name));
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
                let path = |end: &str| {
                    stack
                        .iter()
                        .map(|(m, _)| m.name)
                        .chain([end])
                        .collect::<Vec<_>>()
                        .join(" -> ")
                };
                let Some(child) = modules.get(&name.to_ascii_lowercase()) else {
                    return Err(format!("missing module: {}", path(name)));
                };
                if done.contains(child.name) {
                    continue;
                }
                if !visiting.insert(child.name) {
                    return Err(format!("import cycle: {}", path(child.name)));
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
    Ok(Source { text, parts })
}
