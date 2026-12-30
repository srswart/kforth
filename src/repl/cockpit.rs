//! A review pins a caller, its package resolution and its solution lock.
//! Drafts and example runs always have their own interpreter state.
use super::{Session, WordInfo};
use crate::{
    Span,
    checker::{Op, goals::inspect},
    debug::{Action, Snapshot},
    packages::{LockMode, bundle::Project, lockfile, project},
    syntax::{self, Form},
    synth::{self, Solutions},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
};

pub struct Entry {
    pub name: String,
    pub effect: String,
    pub group: String,
    pub state: &'static str,
    pub source: String,
    pub site: String,
    pub scope: String,
    pub calls: Vec<String>,
    pub callers: Vec<String>,
    pub library: bool,
    pub body: Option<Span>,
}

pub struct Revision {
    pub entries: Vec<Entry>,
    pub session: Option<Session>,
    pub evidence: String,
    pub passed: bool,
}

pub struct Draft {
    pub name: String,
    pub body: String,
    caller: String,
    pub checked: Result<Revision, String>,
    pub origin: String,
    solution: Option<synth::Update>,
}

/// A caller-owned goal assembled from the planner's editable fields.
#[derive(Default)]
pub struct GoalPlan {
    pub name: String,
    pub effect: String,
    pub intent: String,
    pub using: String,
    pub examples: String,
}

impl GoalPlan {
    pub fn declaration(&self) -> Result<String, String> {
        if !syntax::identifier(&self.name) {
            return Err("enter one root word name".into());
        }
        if self.effect.contains(['(', ')', ';'])
            || !self.effect.split_whitespace().any(|s| s == "--")
        {
            return Err("enter a stack effect such as i32 -- i32, without parentheses".into());
        }
        let intent = self.intent.trim();
        if intent.is_empty() || intent.contains(['\n', '\r']) || intent.contains("\"#") {
            return Err("enter one line of intent without a raw-string terminator".into());
        }
        let intent = if intent.contains('"') {
            format!("r#\"{intent}\"#")
        } else {
            format!("\"{intent}\"")
        };
        let mut text = format!("goal: {} ( {} ) {intent}", self.name, self.effect.trim());
        if !self.using.trim().is_empty() {
            if !self.using.split_whitespace().all(|w| {
                syntax::identifier(w)
                    || w.split_once("::")
                        .is_some_and(|(m, n)| syntax::identifier(m) && syntax::identifier(n))
            }) {
                return Err("enter a space-separated list of allowed words".into());
            }
            text.push_str(&format!("\n    using: {}", self.using.trim()));
        }
        let examples = self.examples.trim();
        let tokens = syntax::goals::lexemes(examples).map_err(|e| e.message)?;
        if tokens
            .first()
            .is_none_or(|t| !t.value.eq_ignore_ascii_case("T{"))
            || tokens
                .last()
                .is_none_or(|t| !t.value.eq_ignore_ascii_case("}T"))
            || tokens.iter().any(|t| t.value == ";")
        {
            return Err("enter example assertions such as T{ 3 twice -> 6 }T".into());
        }
        Ok(format!("{text}\n    {examples} ;"))
    }
}

fn verification(record: Option<(u64, [usize; 3])>) -> String {
    use std::time::{Duration, UNIX_EPOCH};
    let Some((seconds, [public, laws, withheld])) = record else {
        return "no verification record".into();
    };
    let time = match seconds {
        n @ 1..=253402300799 => {
            let stamp = humantime::format_rfc3339_seconds(UNIX_EPOCH + Duration::from_secs(n));
            format!("{} UTC", stamp.to_string().trim_end_matches('Z'))
        }
        _ => "time unrecorded".into(),
    };
    format!("{time} · {public} public examples, {withheld} withheld, {laws} laws")
}

pub struct GoalRequest {
    source: String,
    name: String,
    lock: Option<String>,
}

pub struct GoalReply {
    request: GoalRequest,
    proposal: synth::Update,
    model: String,
}

impl GoalRequest {
    pub fn public_fields(&self) -> Result<String, String> {
        synth::public_goal_fields(&self.source, &self.name)
    }
    pub fn send(
        self,
        client: &mut dyn synth::model::Transport,
        cancel: impl Fn() -> bool,
    ) -> Result<GoalReply, String> {
        let proposal = synth::model::word(
            &self.source,
            &self.name.to_ascii_lowercase(),
            client,
            cancel,
        )?;
        Ok(GoalReply {
            request: self,
            proposal,
            model: client.settings().1.into(),
        })
    }
}

pub struct Review {
    dir: PathBuf,
    pub path: PathBuf,
    project: Project,
    solution_lock: Option<String>,
    pub saved: Revision,
    pub draft: Option<Draft>,
    pub trial: bool,
}

impl Review {
    pub fn open(dir: &Path) -> Result<Self, String> {
        let (path, project) = project::open(dir)?;
        let solution_lock = synth::read(&dir.join(synth::FILE))?;
        let saved = revision(
            &project,
            project.caller(),
            &path,
            solution_lock.as_deref(),
            false,
        )?;
        Ok(Self {
            dir: dir.into(),
            path,
            project,
            solution_lock,
            saved,
            draft: None,
            trial: false,
        })
    }

    pub fn active(&self) -> &Revision {
        if self.trial {
            self.draft
                .as_ref()
                .and_then(|d| d.checked.as_ref().ok())
                .unwrap_or(&self.saved)
        } else {
            &self.saved
        }
    }

    /// Add only the reviewed declaration. Existing solutions and source stay bound to their project.
    pub fn plan(&mut self, plan: &GoalPlan) -> Result<(), String> {
        if self.draft.is_some() {
            return Err("discard or save the proposal before adding a goal".into());
        }
        let declaration = plan.declaration()?;
        let caller = format!("{}\n{}\n", self.project.caller(), declaration);
        let checked = revision(
            &self.project,
            &caller,
            &self.path,
            self.solution_lock.as_deref(),
            false,
        )?;
        if (self.saved.session.is_some() && checked.session.is_none())
            || !checked.entries.iter().any(|e| {
                e.name.eq_ignore_ascii_case(&plan.name) && e.state == "pending goal" && !e.library
            })
        {
            return Err(format!("could not add goal: {}", checked.evidence));
        }
        self.write_caller(&caller)?;
        self.reopen()
    }

    pub fn original_body(&self, entry: &Entry) -> Option<&str> {
        Some(&self.project.caller()[entry.body.clone()?])
    }

    pub fn preview(&mut self, name: &str, body: String) -> Result<(), String> {
        let entry = self
            .saved
            .entries
            .iter()
            .find(|e| e.name == name)
            .ok_or("word disappeared")?;
        let span = entry
            .body
            .clone()
            .ok_or("select an ordinary caller-owned word to edit")?;
        let mut caller = self.project.caller().to_owned();
        caller.replace_range(span, &format!("{body} "));
        // Parse only instructions before admitting the edited source as a revision.
        let checked = syntax::goals::body(&body)
            .map_err(|e| e.message)
            .and_then(|_| {
                if syntax::goals::lexemes(&body)
                    .map_err(|e| e.message)?
                    .iter()
                    .any(|t| t.value == ";")
                {
                    return Err("enter a body without a definition terminator".into());
                }
                revision(
                    &self.project,
                    &caller,
                    &self.path,
                    self.solution_lock.as_deref(),
                    true,
                )
            });
        self.draft = Some(Draft {
            name: name.into(),
            body,
            caller,
            checked,
            origin: "entered body".into(),
            solution: None,
        });
        self.trial = false;
        Ok(())
    }

    pub fn request(&self, name: &str) -> Result<GoalRequest, String> {
        if self.draft.is_some() {
            return Err("discard or save the existing proposal first".into());
        }
        self.unchanged()?;
        let source = self.project.assemble()?;
        if !self
            .saved
            .entries
            .iter()
            .any(|w| w.name == name && w.state == "pending goal")
        {
            return Err("select a pending goal".into());
        }
        Ok(GoalRequest {
            source: source.to_string(),
            name: name.into(),
            lock: self.solution_lock.clone(),
        })
    }

    pub fn receive(&mut self, reply: GoalReply) -> Result<(), String> {
        let GoalReply {
            request,
            mut proposal,
            model,
        } = reply;
        self.unchanged()?;
        let source = self.project.assemble()?;
        if self.draft.is_some() || request.source != *source || request.lock != self.solution_lock {
            return Err("review changed during generation".into());
        }
        let name = request.name;
        let key = name.to_ascii_lowercase();
        let lock =
            Solutions::open(&source, self.solution_lock.as_deref()).map_err(|e| e.message)?;
        let body = lock.merge_proposal(&mut proposal, &key)?;
        self.unchanged()?;
        let checked = revision(
            &self.project,
            self.project.caller(),
            &self.path,
            Some(&proposal.lock),
            true,
        );
        let solved = Solutions::open(&source, Some(&proposal.lock)).map_err(|e| e.message)?;
        self.draft = Some(Draft {
            name,
            origin: format!(
                "model {model} · {}",
                verification(solved.review_record(&key))
            ),
            body,
            caller: self.project.caller().into(),
            checked,
            solution: Some(proposal),
        });
        self.trial = false;
        Ok(())
    }

    fn unchanged(&self) -> Result<(), String> {
        let (path, live) = project::open(&self.dir)?;
        if path != self.path
            || live.caller() != self.project.caller()
            || live.resolution().lock_text() != self.project.resolution().lock_text()
            || synth::read(&self.dir.join(synth::FILE))? != self.solution_lock
        {
            return Err("project changed since preview; reopen before saving".into());
        }
        Ok(())
    }

    fn eligible(&self) -> Result<&Draft, String> {
        let d = self.draft.as_ref().ok_or("no proposal")?;
        let rev = d.checked.as_ref().map_err(Clone::clone)?;
        if !rev.passed {
            return Err(rev.evidence.clone());
        }
        Ok(d)
    }

    pub fn activate(&mut self) -> Result<(), String> {
        self.eligible()?;
        self.trial = true;
        Ok(())
    }

    pub fn discard(&mut self) {
        self.trial = false;
        self.draft = None;
    }

    pub fn save(&mut self) -> Result<(), String> {
        let draft = self.eligible()?;
        if let Some(update) = &draft.solution {
            synth::publish(
                &self.dir.join(synth::FILE),
                self.solution_lock.as_deref(),
                update,
                || self.unchanged(),
            )?;
        } else {
            self.write_caller(&draft.caller)?;
        }
        self.reopen()
    }

    fn write_caller(&self, caller: &str) -> Result<(), String> {
        let file = fs::File::open(&self.path).map_err(|e| e.to_string())?;
        file.try_lock().map_err(|e| format!("caller busy: {e}"))?;
        let meta = fs::symlink_metadata(&self.path).map_err(|e| e.to_string())?;
        if !meta.is_file() {
            return Err("saving requires an ordinary caller file".into());
        }
        lockfile::commit_with_permissions(
            &self.path,
            LockMode::Update,
            caller.as_bytes(),
            Some(meta.permissions()),
            || self.unchanged().map_err(io::Error::other),
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn reopen(&mut self) -> Result<(), String> {
        *self =
            Self::open(&self.dir).map_err(|e| format!("published source; reopen failed: {e}"))?;
        Ok(())
    }
}

fn builtin(w: WordInfo) -> Entry {
    Entry {
        name: w.name,
        effect: w.effect,
        group: "Standard".into(),
        state: w.kind,
        source: w.detail,
        site: "bundled vocabulary".into(),
        scope: "standard".into(),
        calls: vec![],
        callers: vec![],
        library: true,
        body: None,
    }
}

fn revision(
    project: &Project,
    caller: &str,
    path: &Path,
    lock: Option<&str>,
    test: bool,
) -> Result<Revision, String> {
    let source = project.resolution().assemble(caller)?;
    if source.len() > super::MAX_INPUT {
        return Err("interactive project exceeds 64 KiB".into());
    }
    let root = source.len() - caller.len();
    let render = |e| source.render(e, &path.display().to_string());
    let program = inspect(&source).map_err(render)?;
    let parsed = &program.input;
    let solutions = Solutions::open(&source, lock).map_err(render)?;
    let goals: BTreeMap<_, _> = parsed.goals.iter().map(|g| (g.index, g)).collect();

    let mut entries = vec![];
    for (i, d) in parsed.definitions.iter().enumerate() {
        let name = parsed.names.path(&d.name);
        let in_caller = d.name.span.start >= root;
        let group = name
            .rsplit_once("::")
            .map_or("Project", |(m, _)| m)
            .to_owned();
        let location = if in_caller {
            let (line, col) = crate::coordinates(caller, d.name.span.start - root);
            format!("{}:{line}:{col}", path.display())
        } else {
            let (base, module) = source.part(d.name.span.start);
            let (line, col) = crate::coordinates(&source[base..], d.name.span.start - base);
            format!("dependency · {module}:{line}:{col}")
        };
        let effect = WordInfo::format_effect(
            d.inputs.iter().map(|v| v.value),
            d.output.as_ref().map(|v| v.value),
        );
        let goal = goals.get(&i);
        let start = parsed.starts[i];
        let body = if goal.is_none()
            && in_caller
            && matches!(d.form, Form::Plain)
            && d.declaration.is_none()
        {
            Some(d.body.first().map_or(d.end.start, |v| v.span.start) - root..d.end.start - root)
        } else {
            None
        };
        let state = if let Some(goal) = goal {
            if solutions.contains(&goal.path) {
                "goal declaration"
            } else {
                "pending goal"
            }
        } else {
            "declared"
        };
        entries.push(Entry {
            name: name.clone(),
            effect,
            group,
            state,
            site: location,
            scope: if parsed.names.visible(&name) {
                "root scope"
            } else {
                "module scope"
            }
            .into(),
            source: source[start..d.end.end].into(),
            calls: vec![],
            callers: vec![],
            library: !in_caller,
            body,
        });
    }

    // Open goals are never executed as stubs. Only a separately checked dictionary
    // with those declarations erased may run; calls to missing words fail checking.
    let ready = (|| -> Result<_, String> {
        let executable = solutions.review_dictionary(&program).map_err(render)?;
        let diagnostic = |e: crate::Diagnostic| e.render("review dictionary", &executable);
        let module = crate::check(&executable).map_err(diagnostic)?;
        let mut links = BTreeMap::new();
        for w in module.words() {
            let calls: BTreeSet<_> = w
                .instructions
                .iter()
                .filter_map(|i| match i.op {
                    Op::Call(id) => Some(module.linked_words()[id].path.clone()),
                    _ => None,
                })
                .collect();
            links.insert(w.path.to_ascii_lowercase(), calls);
        }
        let mut session = Session::default();
        session.evaluate_with(&executable, None, None, false, true)?;
        session.hidden_modules = project.resolution().hidden.clone();
        let (passed, evidence) = if test {
            let report = module.run_tests()?;
            let mut evidence = report.summary();
            let passed = report.failures.is_empty();
            for f in report.failures.into_iter().take(3) {
                evidence.push('\n');
                evidence.push_str(&diagnostic(f));
            }
            (passed, evidence)
        } else {
            (false, "examples available · project tests unrun".into())
        };
        for e in &mut entries {
            let key = e.name.to_ascii_lowercase();
            if let Some(calls) = links.get(&key) {
                e.state = session
                    .words
                    .iter()
                    .find(|w| w.name.eq_ignore_ascii_case(&e.name))
                    .map_or("defined", |w| match w.kind {
                        "word" => "defined",
                        k => k,
                    });
                e.calls = calls.iter().cloned().collect();
            }
        }
        let mut reverse: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for e in &entries {
            for c in &e.calls {
                reverse
                    .entry(c.to_ascii_lowercase())
                    .or_default()
                    .push(e.name.clone());
            }
        }
        for e in &mut entries {
            e.callers = reverse
                .remove(&e.name.to_ascii_lowercase())
                .unwrap_or_default();
        }
        Ok((session, passed, evidence))
    })();
    let (session, passed, mut evidence) = match ready {
        Ok((s, p, e)) => (Some(s), p, e),
        Err(e) if !test => (None, false, format!("execution unavailable: {e}")),
        Err(e) => return Err(e),
    };
    if session.is_some() {
        for (name, origin) in solutions.origins() {
            if let Some(entry) = entries
                .iter_mut()
                .find(|e| e.name.eq_ignore_ascii_case(name))
            {
                entry.source.push_str(&format!(
                    "\nVerified solution · {}\n{origin}",
                    verification(solutions.review_record(name))
                ));
            }
        }
        let pending = entries.iter().filter(|e| e.state == "pending goal").count();
        if pending > 0 {
            evidence.push_str(&format!(
                " · {pending} pending goal(s) excluded from execution"
            ));
        }
    }
    entries.extend(Session::default().words().filter(|w| !w.user).map(builtin));
    entries.sort_by_key(|e| (e.library, e.group.to_lowercase(), e.name.to_lowercase()));
    Ok(Revision {
        entries,
        session,
        passed,
        evidence,
    })
}

pub struct Example {
    pub steps: Vec<String>,
    pub outcome: String,
    pub matches: Option<bool>,
}

pub fn run(revision: &Revision, input: &str) -> Example {
    let expected = syntax::goals::lexemes(input)
        .ok()
        .and_then(|tokens| tokens.into_iter().find(|t| t.value == "=>").map(|t| t.span));
    let (input, expected) = expected.map_or((input, None), |s| {
        (&input[..s.start], Some(input[s.end..].trim_start()))
    });
    let mut steps = vec![];
    let Some(mut scratch) = revision.session.clone() else {
        return Example {
            steps,
            outcome: revision.evidence.clone(),
            matches: expected.map(|_| false),
        };
    };
    let result = scratch.debug(input, &mut |s: &Snapshot| {
        if steps.len() == 128 {
            steps.push("trace window ends here".into());
            return Action::Continue;
        }
        if let Some(f) = s.frames.last() {
            let stack = |items: &crate::debug::Stack| {
                items
                    .items
                    .iter()
                    .map(|v| v.display.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let cells = s
                .storage
                .iter()
                .filter_map(|v| v.value.map(|n| format!("{}={n}", v.name)))
                .collect::<Vec<_>>()
                .join(" ");
            steps.push(format!(
                "{} · {}   [ {} ] ← top   R[ {} ]   {cells}",
                f.word,
                f.at.token,
                stack(&f.data),
                stack(&f.returns)
            ));
        }
        Action::Into
    });
    let succeeded = result.is_ok();
    let mut outcome = match result {
        Ok(stack) => format!("{} {stack}", scratch.take_output())
            .trim()
            .to_owned(),
        Err(e) => format!("rejected: {e}"),
    };
    let matches = expected.map(|want| {
        if !succeeded {
            return false;
        }
        if let Some(text) = want.strip_prefix("utf8 ") {
            let Some(crate::runtime::Value::Buffer(buf)) = scratch.stack.last() else {
                outcome.push_str(" · expected a Buffer on top");
                return false;
            };
            let actual = buf.bytes();
            let bytes = text.as_bytes();
            let diff = actual
                .iter()
                .zip(bytes)
                .position(|(a, b)| a != b)
                .or_else(|| (actual.len() != bytes.len()).then(|| actual.len().min(bytes.len())));
            if let Some(i) = diff {
                let octet = |value: Option<&u8>| value.map_or("EOF".into(), |b| b.to_string());
                let preview = match std::str::from_utf8(actual) {
                    Ok(s) => format!("{:?}", s.chars().take(160).collect::<String>()),
                    Err(_) => format!("binary {:?}", &actual[..actual.len().min(32)]),
                };
                outcome.push_str(&format!(
                    " · byte {i}: expected {}, actual {} · actual ({}) {preview}",
                    octet(bytes.get(i)),
                    octet(actual.get(i)),
                    actual.len()
                ));
                false
            } else {
                outcome.push_str(&format!(" · {} exact bytes", bytes.len()));
                true
            }
        } else {
            want.trim() == outcome
        }
    });
    Example {
        steps,
        outcome,
        matches,
    }
}
