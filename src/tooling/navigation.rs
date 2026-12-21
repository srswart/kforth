//! Translate positions against the same file layout used to check this snapshot.
use super::{Location, Position, Snapshot};
use crate::{Span, checker::navigation::Index};
use std::ops::Range;

#[derive(Debug, PartialEq, Eq)]
pub struct Hover {
    pub location: Location,
    pub description: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Completion {
    pub label: String,
    pub detail: String,
    pub replace: Range<Position>,
}

struct View<'a> {
    index: &'a Index,
    analysis: &'a super::Analysis,
    caller: &'a str,
    root: &'a super::Root,
    layout: &'a [(usize, usize)],
    start: usize,
    byte: usize,
}

impl View<'_> {
    fn locate(&self, snapshot: &Snapshot, span: Span) -> Location {
        let part = self
            .layout
            .partition_point(|(start, _)| *start <= span.start);
        let (offset, index) = self.layout[part - 1];
        snapshot.location(
            self.root.file(self.caller, index),
            span.start - offset..span.end - offset,
        )
    }
}

impl Snapshot {
    // An attachment can be shared. Never choose a caller by map order when
    // two checked contexts disagree about the result.
    fn query<T: PartialEq>(
        &self,
        file: &str,
        position: Position,
        f: impl Fn(View<'_>) -> T,
    ) -> Option<T> {
        let local = self.0.encoding.offset(self.text(file)?, position)?;
        let mut result = None;
        for (caller, root) in &self.0.roots {
            let number = if caller == file {
                0
            } else if let Some(i) = root.libraries.iter().position(|(id, _)| id == file) {
                i + 1
            } else {
                continue;
            };
            let analysis = self.checked(caller, root);
            let Some(index) = analysis.index.as_ref() else {
                continue;
            };
            let &(start, _) = analysis.layout.iter().find(|(_, n)| *n == number)?;
            let next = f(View {
                analysis,
                index,
                caller,
                root,
                layout: &analysis.layout,
                start,
                byte: start + local,
            });
            if result.as_ref().is_some_and(|old| *old != next) {
                return None;
            }
            result = Some(next);
        }
        result
    }

    /// The checked call effect, or a declaration when specialization is unavailable.
    pub fn hover(&self, file: &str, position: Position) -> Option<Hover> {
        self.query(file, position, |view| {
            let mut info = view.index.info(view.byte)?;
            if let Some((_, detail)) = info
                .origins
                .first()
                .and_then(|s| view.analysis.origins.get(&s.start))
            {
                info.description.push_str(&format!(
                    "\nkforth.solve.lock · static check only · {detail}"
                ));
            }
            Some(Hover {
                location: view.locate(self, info.span),
                description: info.description,
            })
        })?
    }

    /// Generated words return their invocation first and the defining recipe second.
    pub fn definitions(&self, file: &str, position: Position) -> Vec<Location> {
        self.query(file, position, |view| {
            view.index
                .info(view.byte)
                .into_iter()
                .flat_map(|info| info.origins)
                .flat_map(|span| {
                    let lock = view
                        .analysis
                        .origins
                        .get(&span.start)
                        .map(|(site, _)| site.clone());
                    std::iter::once(view.locate(self, span)).chain(lock)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
    }

    /// Replace the entire current spelling, including a module qualifier.
    pub fn completions(&self, file: &str, position: Position) -> Vec<Completion> {
        self.query(file, position, |view| {
            let text = self.text(file).unwrap();
            let span = match view.index.replacement(view.byte) {
                Some(span) => span,
                None if crate::syntax::word_gap(&text[..view.byte - view.start]) => {
                    view.byte..view.byte
                }
                _ => return Vec::new(),
            };
            let prefix = &text[span.start - view.start..view.byte - view.start];
            let replace = view.locate(self, span).range;
            view.index
                .choices(prefix, view.byte)
                .into_iter()
                .map(|(label, detail)| Completion {
                    label,
                    detail,
                    replace: replace.clone(),
                })
                .collect()
        })
        .unwrap_or_default()
    }
}
