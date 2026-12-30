//! Checked synthesis. The driver owns file access and publication.
mod enumerate;
mod gate;
mod lock;
#[cfg(not(target_arch = "wasm32"))]
pub mod model;
mod propose;
#[cfg(not(target_arch = "wasm32"))]
pub mod study;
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

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn public_goal_fields(source: &str, name: &str) -> Result<String, String> {
    let p = inspect(source).map_err(|e| e.message)?;
    let n = p
        .input
        .goals
        .iter()
        .position(|g| g.path.eq_ignore_ascii_case(name))
        .ok_or("unknown goal")?;
    serde_json::to_string_pretty(&propose::Request::new(&p, n).public()).map_err(|e| e.to_string())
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

    pub(crate) fn static_input<'a>(&'a self, source: &'a str) -> Result<Input<'a>, Diagnostic> {
        self.resolve(inspect(source)?, false)
    }
    fn validate_entry(
        p: &Program<'_>,
        n: usize,
        entry: &lock::Entry,
        run: bool,
    ) -> Result<(), Diagnostic> {
        let g = &p.input.goals[n];
        let fail = |reason: &str| {
            open_goal(
                p.input.definitions[g.index].name.span.clone(),
                &g.path,
                reason,
            )
        };
        let (spec, vocab) = lock::identity(p, n);
        if entry.spec != spec {
            return Err(fail("stale specification"));
        }
        if run {
            let counts = gate::check(p, n, &entry.body).map_err(|e| {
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
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn review_record(&self, name: &str) -> Option<(u64, [usize; 3])> {
        self.0
            .get(name)
            .map(|entry| (entry.origin.unix_seconds, entry.passed))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn contains(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    /// Replay each present solution. Erase missing declarations only in the
    /// disposable dictionary, which the caller must check before execution.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn review_dictionary(&self, p: &Program<'_>) -> Result<String, Diagnostic> {
        let mut out = p.source.to_owned();
        for (n, g) in p.input.goals.iter().enumerate().rev() {
            let def = &p.input.definitions[g.index];
            if let Some(entry) = self.0.get(&g.path) {
                Self::validate_entry(p, n, entry, true)?;
                out.replace_range(
                    p.input.starts[g.index]..def.end.end,
                    &resolved_word(p.source, p.input.starts[g.index], g, def, &entry.body),
                );
            } else {
                let span = p.input.starts[g.index]..def.end.end;
                let blank: String = out[span.clone()]
                    .bytes()
                    .map(|b| if b == b'\n' { '\n' } else { ' ' })
                    .collect();
                out.replace_range(span, &blank);
            }
        }
        Ok(out)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn merge_proposal(
        mut self,
        update: &mut Update,
        name: &str,
    ) -> Result<String, String> {
        let mut generated = lock::decode(&update.lock)?;
        let entry = generated.remove(name).ok_or("missing generated word")?;
        let body = entry.body.clone();
        self.0.insert(name.into(), entry);
        update.lock = lock::encode(&self.0)?;
        Ok(body)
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
            Self::validate_entry(&p, n, entry, run)?;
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

pub(super) fn count(n: usize, unit: &str) -> String {
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

pub struct Update {
    pub report: String,
    pub lock: String,
    /// Private, reproducible body attempts. Keep out of both locks.
    pub trace: Vec<String>,
}

pub fn solve(
    source: &str,
    previous: Option<&str>,
    goal: Option<&str>,
    replay: Option<&str>,
    time: u64,
    cancel: impl Fn() -> bool,
) -> Result<Update, String> {
    solve_inner(
        source,
        previous,
        goal,
        replay,
        time,
        cancel,
        #[cfg(not(target_arch = "wasm32"))]
        None,
    )
}

fn solve_inner(
    source: &str,
    previous: Option<&str>,
    goal: Option<&str>,
    replay: Option<&str>,
    time: u64,
    cancel: impl Fn() -> bool,
    #[cfg(not(target_arch = "wasm32"))] mut transport: Option<&mut dyn model::Transport>,
) -> Result<Update, String> {
    use std::fmt::Write;
    if source.len() > 1024 * 1024 {
        return Err("solve input exceeds 1 MiB".into());
    }
    let p = inspect(source).map_err(|e| e.render("input", source))?;
    let mut solutions = Solutions::open(source, previous).map_err(|e| e.render("input", source))?;
    let mut report = String::new();
    let mut trace = vec![];
    let mut selected = 0;
    for (i, g) in p.input.goals.iter().enumerate() {
        if goal.is_some_and(|name| !g.path.eq_ignore_ascii_case(name)) {
            continue;
        }
        selected += 1;
        if g.cases.len() < 3 && p.plans[i].laws.is_empty() {
            writeln!(
                report,
                "warning · {} has fewer than three examples and no laws",
                g.path
            )
            .unwrap();
        }
        let mut offline = propose::Audit::default();
        let local = if let Some(text) = replay {
            if text.len() > 65536 || text.lines().count() > 8 {
                return Err("replay expects up to eight body lines within 64 KiB".into());
            }
            let mut replay = propose::Replay::new(text.lines().map(|s| vec![s.into()]).collect());
            propose::search(&p, i, &mut replay, time, &cancel)
        } else {
            propose::record(
                &p,
                i,
                &mut enumerate::Enumeration::new(&p, i),
                time,
                &cancel,
                &mut offline,
            )
        };
        #[cfg(not(target_arch = "wasm32"))]
        let local = if offline.exhausted
            && let Some(client) = transport.as_deref_mut()
        {
            writeln!(
                report,
                "Enumeration exhausted after {}",
                count(offline.attempts.len(), "attempt")
            )
            .unwrap();
            trace.push(serde_json::to_string(&offline.attempts).unwrap());
            model::generate(&p, i, client, time, &cancel, &mut propose::Audit::default())
        } else {
            local
        };
        let found = local.map_err(|e| format!("{} · {e}", g.path))?;
        let e = found.entry;
        let [shown, laws, hidden] = e.passed;
        let old = solutions
            .0
            .get(&g.path)
            .map_or("<open>", |e| e.body.as_str());
        writeln!(report, "{}\n- {old}\n+ {}", g.path, e.body).unwrap();
        writeln!(
            report,
            "{}{} · {} in {} · {}",
            e.origin.proposer,
            e.origin
                .model
                .as_ref()
                .map_or_else(String::new, |s| format!(" {s}")),
            count(e.origin.attempts, "attempt"),
            count(e.origin.rounds, "round"),
            count(
                if e.origin.model.is_some() {
                    e.origin.attempts
                } else {
                    0
                },
                "HTTP call"
            )
        )
        .unwrap();
        writeln!(
            report,
            "{shown} shown, {}, {hidden} withheld · seed {}\nSHA-256 {}",
            count(laws, "law"),
            e.law_seed,
            e.hash
        )
        .unwrap();
        trace.push(serde_json::to_string(&found.trace).unwrap());
        solutions.0.insert(g.path.clone(), e);
    }
    if selected == 0 {
        return Err(format!("no matching goal {}", goal.unwrap_or("")));
    }
    if cancel() {
        return Err("solve cancelled".into());
    }
    let lock = lock::encode(&solutions.0)?;
    lock::decode(&lock)?;
    Ok(Update {
        report,
        lock,
        trace,
    })
}

/// Stage beside the destination. Re-read inputs and the old revision after
/// syncing, just before the atomic create or replace.
pub fn publish(
    path: &Path,
    previous: Option<&str>,
    update: &Update,
    check: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    use crate::packages::LockMode;
    let mode = if previous.is_some() {
        LockMode::Update
    } else {
        LockMode::Create
    };
    let current = if previous.is_some() {
        let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
        f.try_lock()
            .map_err(|e| format!("solution lock busy: {e}"))?;
        Some(f)
    } else {
        None
    };
    let result = lockfile::commit(path, mode, update.lock.as_bytes(), || {
        check().map_err(io::Error::other)?;
        if read(path).map_err(io::Error::other)?.as_deref() != previous {
            return Err(io::Error::other("solution lock changed during search"));
        }
        Ok(())
    });
    drop(current);
    result.map_err(|e| format!("{}: {e}", path.display()))
}

impl Solutions {
    /// Produce ordinary definitions for a session after replaying the gate.
    /// Keep test probes private. The file checker retains them on its own IR.
    pub fn materialize(&self, source: &str) -> Result<String, String> {
        self.verify(source).map_err(|e| e.render("input", source))?;
        let input = syntax::parse_input(source, false).map_err(|e| e.message)?;
        let mut out = source.to_string();
        for g in input.goals.iter().rev() {
            let def = &input.definitions[g.index];
            let start = input.starts[g.index];
            let word = resolved_word(source, start, g, def, &self.0[&g.path].body);
            out.replace_range(start..def.end.end, &word);
        }
        Ok(out)
    }
    pub fn origins(&self) -> impl Iterator<Item = (&str, String)> {
        self.0.iter().map(|(name, e)| {
            (
                name.as_str(),
                format!(
                    "{}{} · {} · {} · {}",
                    e.origin.proposer,
                    e.origin
                        .model
                        .as_ref()
                        .map_or_else(String::new, |s| format!(" {s}")),
                    count(e.origin.attempts, "attempt"),
                    e.hash,
                    e.body
                ),
            )
        })
    }
}

fn resolved_word(
    source: &str,
    item_start: usize,
    g: &syntax::goals::Goal,
    def: &syntax::Definition,
    body: &str,
) -> String {
    let prefix = &source[item_start..g.start.start];
    let mut word = format!(
        "{prefix}: {} {} ",
        def.name.value,
        &source[g.signature.clone()]
    );
    for clause in syntax::goals::Goal::clauses(def) {
        word.push_str(&source[clause]);
        word.push(' ');
    }
    word.push_str(body);
    word.push_str(" ;");
    word
}
