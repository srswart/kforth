//! Offline synthesis. The driver owns file access and publication.
mod enumerate;
mod gate;
mod lock;
mod propose;
#[cfg(test)]
mod tests;

use crate::packages::lockfile;
use crate::{
    Diagnostic, Span,
    checker::{
        self, CheckedModule,
        goals::{Program, inspect},
    },
    syntax::{self, Input, Test},
};
pub use lock::FILE;
use std::{io, path::Path};

pub fn has_goals(source: &str) -> Result<bool, Diagnostic> {
    Ok(!syntax::parse_input(source, true)?.goals.is_empty())
}

pub fn read(path: &Path) -> Result<Option<String>, String> {
    match lockfile::read_lock(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn open_goal(span: Span, name: &str, reason: &str) -> Diagnostic {
    Diagnostic::new(
        span,
        format!("open goal `{name}` ({reason}), run kforth solve FILE --goal {name}"),
    )
}

/// A parsed lock carries no authority. Only verify can produce executable code.
#[derive(Default)]
pub struct Solutions(lock::Lock);
impl Solutions {
    pub fn open(source: &str, saved: Option<&str>) -> Result<Self, Diagnostic> {
        let Some(bytes) = saved else {
            return Ok(Self::default());
        };
        let input = syntax::parse_input(source, false)?;
        let Some(g) = input.goals.first() else {
            return Ok(Self::default());
        };
        lock::decode(bytes)
            .map(Self)
            .map_err(|e| open_goal(input.definitions[g.index].name.span.clone(), &g.path, &e))
    }
    pub fn load(source: &str, path: &Path) -> Result<Self, Diagnostic> {
        if !has_goals(source)? {
            return Ok(Self::default());
        }
        let saved = read(path).map_err(|e| {
            let input = syntax::parse_input(source, true).unwrap();
            let g = &input.goals[0];
            open_goal(input.definitions[g.index].name.span.clone(), &g.path, &e)
        })?;
        Self::open(source, saved.as_deref())
    }
    pub fn verify<'a>(&'a self, source: &'a str) -> Result<CheckedModule<'a>, Diagnostic> {
        let p = inspect(source)?;
        let input = self.resolve(p, true)?;
        checker::lower(input)
    }

    // Editor calls only the static half. A shape check is never executable evidence.
    fn resolve<'a>(&'a self, p: Program<'a>, run: bool) -> Result<Input<'a>, Diagnostic> {
        let mut input = p.input.clone();
        for (n, g) in p.input.goals.iter().enumerate() {
            let def = &mut input.definitions[g.index];
            let fail = |reason: &str| open_goal(def.name.span.clone(), &g.path, reason);
            let entry = self
                .0
                .get(&g.path)
                .ok_or_else(|| fail("missing solution"))?;
            let (spec, vocab) = lock::identity(&p, n);
            if entry.spec != spec {
                return Err(fail("stale specification"));
            }
            if run {
                let counts = gate::check(&p, n, &entry.body).map_err(|e| {
                    let detail = if e.hidden { String::new() } else { e.reason };
                    fail(&format!(
                        "{}{:?} {detail}",
                        if e.inconclusive { "inconclusive " } else { "" },
                        e.stage
                    ))
                })?;
                if counts != entry.passed {
                    return Err(fail("incorrect verification counts"));
                }
            } else {
                if entry.vocabulary != vocab {
                    return Err(fail("changed vocabulary"));
                }
                p.candidate(n, &entry.body).map_err(|e| fail(&e.message))?;
            }
            def.body = syntax::goals::body(&entry.body).map_err(|e| fail(&e.message))?;
            checker::goals::locate(&mut def.body, &def.name.span);
            if !g.cases.is_empty() {
                input.tests.push(Test {
                    name: def.name.clone(),
                    cases: g.cases.clone(),
                });
            }
        }
        input.goals.clear();
        Ok(input)
    }
}
