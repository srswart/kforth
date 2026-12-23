//! Native keyboard frontend for the project review session.
mod workbench;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{
        self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEvent, KeyEventKind,
        KeyModifiers,
    },
    execute, queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use kforth::repl::cockpit::{self, Entry, Example, GoalPlan, Review};
use std::{
    ffi::OsString,
    io::{self, IsTerminal, Write},
    path::Path,
};
use unicode_width::UnicodeWidthChar;
use workbench::{Console, FIELDS};

struct Screen;
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(
            io::stdout(),
            ResetColor,
            DisableBracketedPaste,
            Show,
            LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}

const KEYS: &str =
    "n plan   g generate   : console   e compare   / find   Tab filter   ? keys   q quit";
const HELP: &str = "Browse words\nn           Plan a word: name, effect, intent, vocabulary and examples\n:           Live project REPL (Enter runs, ↑ recalls, Esc browses)\n            Stack and storage persist between submissions. reset restores the active project.\n↑ / ↓       Select a word\n/           Search qualified names (empty clears)\nTab         Project → pending goals → all vocabulary\nc / b       Inspect direct callees / callers\nBackspace   Return from related words\nPgUp/PgDn   Scroll source, evidence or keys\n\nReview a body\ne           Run an expression on fresh saved and proposed states\n            Optional expected stack: 7 3 + => [ 10 ]\n            Compare a Buffer: expression => utf8 expected text\n[ / ]       Previous / next pre-instruction stop\ng           Generate for a pending goal (enter trusted profile to send)\np           Enter a replacement body for a project word\na           Try the checked proposal in this session\nd           Discard the proposal and return to saved\ns           Review save, then press Enter to publish\nr           Reopen the project (discard a draft first)\nEsc         Cancel input or close this help\nq           Leave the cockpit";

#[derive(Clone, Copy, PartialEq)]
enum Input {
    Search,
    Plan(usize),
    Console,
    Example,
    Body,
    Profile,
    Save,
}
struct Editor {
    mode: Input,
    text: String,
    caret: usize,
}
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
struct Pending {
    cancelled: Arc<AtomicBool>,
    replies: mpsc::Receiver<Result<cockpit::GoalReply, String>>,
    name: String,
}
impl Drop for Pending {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}
struct Ui {
    review: Review,
    plan: GoalPlan,
    console: Console,
    pending: Option<Pending>,
    filter: usize,
    query: String,
    selected: usize,
    scroll: usize,
    related: Option<Vec<String>>,
    history: Vec<(usize, String, usize, Option<Vec<String>>)>,
    message: String,
    editor: Option<Editor>,
    example: String,
    runs: Vec<(&'static str, Example)>,
    step: usize,
    help: bool,
    public_fields: String,
}

impl Ui {
    fn new(review: Review) -> Self {
        Self {
            review,
            plan: GoalPlan::default(),
            console: Console::default(),
            pending: None,
            filter: 0,
            query: String::new(),
            selected: 0,
            scroll: 0,
            related: None,
            history: vec![],
            message: String::new(),
            editor: None,
            example: String::new(),
            runs: vec![],
            step: 0,
            help: false,
            public_fields: String::new(),
        }
    }
    fn collect_reply(&mut self) {
        let Some(p) = &self.pending else {
            return;
        };
        let reply = match p.replies.try_recv() {
            Ok(reply) => reply,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Err("model worker stopped".into()),
        };
        self.pending = None;
        self.message = match reply.and_then(|r| self.review.receive(r)) {
            Ok(()) => {
                "Model proposal ready for review · e compare · a try · s save · d discard".into()
            }
            Err(e) => e,
        };
        self.runs.clear();
        self.scroll = 0;
    }
    fn entries(&self) -> Vec<&Entry> {
        let revision = self.review.active();
        let query = self.query.to_lowercase();
        revision.entries.iter().filter(|e| match &self.related {
            Some(names)=>names.iter().any(|n|n.eq_ignore_ascii_case(&e.name)),
            None=>(self.filter==2 || !e.library) && (self.filter!=1 || e.state=="pending goal")
        } && e.name.to_lowercase().contains(&query)).collect()
    }
    fn focus_word(&mut self, name: &str, filter: usize) {
        self.filter = filter;
        self.related = None;
        self.history.clear();
        self.query.clear();
        let index = self
            .entries()
            .iter()
            .position(|e| e.name.eq_ignore_ascii_case(name))
            .unwrap_or(0);
        self.select(index);
    }

    fn edit(&mut self, mode: Input, text: String) {
        self.editor = Some(Editor {
            mode,
            caret: text.len(),
            text,
        });
        self.help = false;
    }
    fn related(&mut self, callers: bool) {
        let rows = self.entries();
        let Some(word) = rows.get(self.selected) else {
            return;
        };
        let names = if callers { &word.callers } else { &word.calls };
        if names.is_empty() {
            self.message = "No direct word calls recorded in that direction".into();
            return;
        }
        let names = names.clone();
        self.history.push((
            self.filter,
            std::mem::take(&mut self.query),
            self.selected,
            self.related.take(),
        ));
        self.related = Some(names);
        self.select(0);
    }
    fn select(&mut self, index: usize) {
        self.selected = index;
        self.scroll = 0;
        self.runs.clear();
        self.step = 0;
        self.message.clear();
    }
    fn run_example(&mut self) {
        let source = &self.example;
        self.runs = vec![("Saved", cockpit::run(&self.review.saved, source))];
        if let Some(Ok(rev)) = self.review.draft.as_ref().map(|d| &d.checked) {
            self.runs.push(("Proposed", cockpit::run(rev, source)));
        }
        self.step = 0;
        self.scroll = 0;
    }
    fn paste(&mut self, text: &str) {
        let Some(ed) = &mut self.editor else { return };
        if matches!(ed.mode, Input::Save | Input::Plan(5)) {
            return;
        }
        if text.chars().any(char::is_control) || text.len() + ed.text.len() > 2048 {
            self.message = "Paste one line of up to 2048 bytes".into();
            return;
        }
        ed.text.insert_str(ed.caret, text);
        ed.caret += text.len();
    }
    fn key(&mut self, k: KeyEvent, dir: &Path) -> Result<bool, String> {
        use KeyCode::*;
        if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == Char('c') {
            return Ok(false);
        }
        if let Some(ed) = &mut self.editor {
            match k.code {
                Esc => {
                    self.editor = None;
                }
                BackTab if matches!(ed.mode, Input::Plan(step) if step > 0) => {
                    let Input::Plan(step) = ed.mode else {
                        unreachable!()
                    };
                    if step < 5 {
                        *workbench::field(&mut self.plan, step) = ed.text.clone();
                    }
                    let text = workbench::field(&mut self.plan, step - 1).clone();
                    self.edit(Input::Plan(step - 1), text);
                    self.message.clear();
                }
                Up if ed.mode == Input::Console => {
                    ed.text.clone_from(&self.console.last);
                    ed.caret = ed.text.len();
                }
                Enter => {
                    let ed = self.editor.take().unwrap();
                    match ed.mode {
                        Input::Plan(step) => {
                            if step < 5 {
                                *workbench::field(&mut self.plan, step) = ed.text;
                                let next = if step == 4 {
                                    String::new()
                                } else {
                                    workbench::field(&mut self.plan, step + 1).clone()
                                };
                                self.edit(Input::Plan(step + 1), next);
                                self.message.clear();
                                if step == 4 {
                                    self.plan.declaration()?;
                                }
                            } else {
                                self.edit(Input::Plan(5), String::new());
                                self.review.plan(&self.plan)?;
                                let name = self.plan.name.clone();
                                self.editor = None;
                                self.focus_word(&name, 1);
                                self.example.clear();
                                self.console = Console::default();
                                self.message =
                                    format!("Planned {name} · g generates · n plans another");
                            }
                        }
                        Input::Console => {
                            self.edit(Input::Console, String::new());
                            self.console.submit(self.review.active(), &ed.text)?;
                            self.message.clear();
                        }
                        Input::Search => {
                            self.query = ed.text;
                            self.select(0);
                        }
                        Input::Example => {
                            self.example = ed.text;
                            self.run_example();
                        }
                        Input::Body => {
                            let name = self
                                .entries()
                                .get(self.selected)
                                .ok_or("select a word")?
                                .name
                                .clone();
                            let was_trial = self.review.trial;
                            self.review.preview(&name, ed.text)?;
                            if was_trial {
                                self.console = Console::default();
                            }
                            self.scroll = 0;
                            if !self.example.is_empty() {
                                self.run_example();
                            }
                        }
                        Input::Profile => {
                            let name = self
                                .entries()
                                .get(self.selected)
                                .ok_or("select a goal")?
                                .name
                                .clone();
                            let started = std::time::Instant::now();
                            if ed.text.trim().is_empty() {
                                return Err("enter a named trusted profile".into());
                            }
                            let request = self.review.request(&name)?;
                            let dir = dir.to_owned();
                            let (sender, replies) = mpsc::channel();
                            let cancelled = Arc::new(AtomicBool::new(false));
                            let stop = cancelled.clone();
                            std::thread::spawn(move || {
                                let response = super::provider::Client::interactive(
                                    &dir,
                                    started,
                                    Some(ed.text.trim()),
                                )
                                .and_then(|mut client| {
                                    request.send(&mut client, || {
                                        stop.load(Ordering::Relaxed)
                                            || started.elapsed()
                                                > super::provider::INTERACTIVE_DEADLINE
                                    })
                                });
                                let _ = sender.send(response);
                            });
                            self.pending = Some(Pending {
                                cancelled,
                                replies,
                                name,
                            });
                            self.runs.clear();
                            self.scroll = 0;
                        }
                        Input::Save => {
                            let name = self
                                .review
                                .draft
                                .as_ref()
                                .ok_or("no proposal")?
                                .name
                                .clone();
                            self.review.save()?;
                            self.focus_word(&name, 0);
                            self.console = Console::default();
                            self.runs.clear();
                            self.message = "Saved and reopened the project".into();
                        }
                    }
                }
                PageDown => self.scroll = self.scroll.saturating_add(5),
                PageUp => self.scroll = self.scroll.saturating_sub(5),
                _ if matches!(ed.mode, Input::Save | Input::Plan(5)) => {}
                Char('u') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                    ed.text.clear();
                    ed.caret = 0;
                }
                Char(c) if !c.is_control() && ed.text.len() + c.len_utf8() <= 2048 => {
                    ed.text.insert(ed.caret, c);
                    ed.caret += c.len_utf8();
                }
                Home => ed.caret = 0,
                End => ed.caret = ed.text.len(),
                Left | Backspace if ed.caret > 0 => {
                    let prev = ed.text[..ed.caret].char_indices().next_back().unwrap().0;
                    if k.code == Backspace {
                        ed.text.drain(prev..ed.caret);
                    }
                    ed.caret = prev;
                }
                Right | Delete if ed.caret < ed.text.len() => {
                    let end = ed.caret + ed.text[ed.caret..].chars().next().unwrap().len_utf8();
                    if k.code == Delete {
                        ed.text.drain(ed.caret..end);
                    } else {
                        ed.caret = end;
                    }
                }
                _ => {}
            }
            return Ok(true);
        }
        if self.help && !matches!(k.code, PageDown | PageUp) {
            self.help = false;
            self.scroll = 0;
            return Ok(true);
        }
        let count = self.entries().len();
        match k.code {
            Char('q') | Esc => return Ok(false),
            Up | Char('k') => self.select(self.selected.saturating_sub(1)),
            Down | Char('j') => self.select((self.selected + 1).min(count.saturating_sub(1))),
            Tab => {
                self.filter = (self.filter + 1) % 3;
                self.related = None;
                self.history.clear();
                self.select(0);
            }
            Char('n') => {
                if self.pending.is_some() || self.review.draft.is_some() {
                    return Err("finish or discard the current proposal before planning".into());
                }
                self.plan = GoalPlan::default();
                self.message.clear();
                self.scroll = 0;
                self.edit(Input::Plan(0), String::new());
            }
            Char(':') => {
                self.scroll = 0;
                self.message.clear();
                self.edit(Input::Console, String::new());
            }
            Char('/') => self.edit(Input::Search, self.query.clone()),
            Char('?') => {
                self.help = true;
                self.scroll = 0;
            }
            PageDown => self.scroll = self.scroll.saturating_add(5),
            PageUp => self.scroll = self.scroll.saturating_sub(5),
            Char('c') => self.related(false),
            Char('b') => self.related(true),
            Backspace => {
                if let Some((f, q, i, r)) = self.history.pop() {
                    self.filter = f;
                    self.query = q;
                    self.related = r;
                    self.select(i);
                }
            }
            Char('e') => self.edit(Input::Example, self.example.clone()),
            Char(']') => {
                self.step = (self.step + 1).min(
                    self.runs
                        .iter()
                        .map(|(_, r)| r.steps.len())
                        .max()
                        .unwrap_or(0)
                        .saturating_sub(1),
                )
            }
            Char('[') => self.step = self.step.saturating_sub(1),
            Char('g') => {
                if self.pending.is_some() {
                    return Err("a request is already running".into());
                }
                if self.review.draft.is_some() {
                    return Err("discard or save the proposal first".into());
                }
                if !self
                    .entries()
                    .get(self.selected)
                    .is_some_and(|w| w.state == "pending goal")
                {
                    return Err("select a pending goal to generate".into());
                }
                let fields = self
                    .review
                    .request(&self.entries()[self.selected].name)?
                    .public_fields()?;
                let profiles = super::provider::named_profiles(dir)
                    .unwrap_or_else(|e| format!("{e} · configure a named profile in the project"));
                self.public_fields = format!("Project profiles\n{profiles}\n\n{fields}");
                self.scroll = 0;
                self.edit(Input::Profile, String::new());
            }
            Char('p') => {
                if self.pending.is_some() {
                    return Err("discard the pending request before entering a body".into());
                }
                let name = &self
                    .entries()
                    .get(self.selected)
                    .ok_or("select a word")?
                    .name;
                if self.review.draft.as_ref().is_some_and(|d| &d.name != name) {
                    return Err("discard or save the existing proposal first".into());
                }
                let entry = self
                    .review
                    .saved
                    .entries
                    .iter()
                    .find(|e| &e.name == name)
                    .ok_or("select a saved word")?;
                if entry.body.is_none() {
                    return Err("only ordinary caller-owned definitions can be edited".into());
                }
                self.edit(
                    Input::Body,
                    self.review
                        .draft
                        .as_ref()
                        .map(|d| d.body.clone())
                        .unwrap_or_default(),
                );
            }
            Char('a') => {
                self.review.activate()?;
                let name = self.review.draft.as_ref().unwrap().name.clone();
                self.focus_word(&name, 0);
                self.console = Console::default();
                self.message = "Proposal active in session · fresh state".into();
            }
            Char('d') => {
                self.pending = None;
                if self.review.trial {
                    self.console = Console::default();
                }
                self.review.discard();
                self.runs.clear();
                self.message = "Proposal discarded · saved revision active".into();
            }
            Char('s') => {
                if self.review.draft.is_none() {
                    return Err("no proposal to save".into());
                }
                self.edit(Input::Save, String::new());
            }
            Char('r') => {
                if self.review.draft.is_some() {
                    return Err("discard or save the proposal before reopening".into());
                }
                *self = Self::new(Review::open(dir)?);
            }
            _ => {}
        }
        Ok(true)
    }
    fn details(&self, word: Option<&&Entry>) -> String {
        if let Some(Input::Plan(step)) = self.editor.as_ref().map(|e| e.mode) {
            return workbench::plan_view(&self.plan, step);
        }
        if self
            .editor
            .as_ref()
            .is_some_and(|ed| ed.mode == Input::Profile)
        {
            return format!(
                "Public goal fields · PgDn to inspect\n{}",
                self.public_fields
            );
        }
        if self.help {
            return HELP.into();
        }
        let Some(w) = word else {
            return "No matching words. Press n to plan a word, / to search or Tab to change the filter.".into();
        };
        let mut lines = vec![
            format!("{}   ( {} )", w.name, w.effect),
            format!("{} · {} · {} · {}", w.group, w.state, w.scope, w.site),
        ];
        if w.state == "pending goal" && self.review.draft.is_none() {
            lines.push("Next: g to review the goal and choose a model profile.".into());
        }
        if !self.runs.is_empty() {
            lines.push(format!("\nInterpreter example   {}", self.example));
            for (label, r) in &self.runs {
                let verdict = match r.matches {
                    Some(true) => "  PASS",
                    Some(false) => "  FAIL",
                    None => "",
                };
                lines.push(format!("{label}   {}{verdict}", r.outcome));
                if let Some(step) = r.steps.get(self.step) {
                    lines.push(format!(
                        "  Before {}/{}   {step}",
                        self.step + 1,
                        r.steps.len()
                    ));
                }
            }
        }
        if let Some(d) = &self.review.draft {
            lines.push(format!(
                "\nProposal for {}   {}",
                d.name,
                if self.review.trial {
                    "active in session"
                } else {
                    "unsaved"
                }
            ));
            if let Some(original) = self
                .review
                .saved
                .entries
                .iter()
                .find(|e| e.name == d.name)
                .and_then(|e| self.review.original_body(e))
            {
                for l in original.trim_end().lines() {
                    lines.push(format!("- {l}"));
                }
            }
            lines.push(format!("+ {}   ({})", d.body, d.origin));
            lines.push(match &d.checked {
                Ok(v) => format!("Checked · {}", v.evidence),
                Err(e) => format!("Checker rejected · {e}"),
            });
        }
        lines.extend([
            format!("\nActive declaration\n{}", w.source),
            format!("\nCalls   {}", w.calls.join(", ")),
            format!("Called by   {}", w.callers.join(", ")),
            self.review.saved.evidence.clone(),
        ]);
        lines.join("\n")
    }
    fn draw(&mut self, out: &mut impl Write) -> io::Result<()> {
        let (width, height) = terminal::size()?;
        let width = width as usize;
        let height = height as usize;
        queue!(out, Hide, Clear(ClearType::All))?;
        let mut row =
            |x: usize, y: usize, limit: usize, text: &str, color: Color| -> io::Result<()> {
                if y < height && x < width {
                    queue!(
                        out,
                        MoveTo(x as u16, y as u16),
                        SetForegroundColor(color),
                        Print(clip(text, limit.min(width - x)))
                    )?;
                }
                Ok(())
            };
        let cyan = Color::Cyan;
        let white = Color::White;
        let dim = Color::Grey;
        let rows = self.entries();
        let selection = rows.get(self.selected);
        let mode = if self.review.trial {
            "SESSION TRIAL"
        } else {
            "SAVED ACTIVE"
        };
        row(
            0,
            0,
            width,
            &format!(" kforth  /  {}    {mode}", self.review.path.display()),
            cyan,
        )?;
        let filter = if self.related.is_some() {
            "related"
        } else {
            ["project", "pending goals", "all words"][self.filter]
        };
        row(
            0,
            1,
            width,
            &format!(
                " {filter} · {} words    {}  {}",
                rows.len(),
                self.query,
                self.pending
                    .as_ref()
                    .map(|p| format!("Generating {} · d cancels", p.name))
                    .unwrap_or_default()
            ),
            dim,
        )?;
        let split = if width >= 72 { (width / 3).min(38) } else { 0 };
        let page = height.saturating_sub(5);
        if split > 0 {
            let start = self
                .selected
                .saturating_sub(page / 2)
                .min(rows.len().saturating_sub(page));
            for (n, e) in rows.iter().skip(start).take(page).enumerate() {
                let chosen = start + n == self.selected;
                let marker = if chosen { "▸" } else { " " };
                row(
                    0,
                    2 + n,
                    split - 1,
                    &format!("{marker} {}  {}", e.name, e.state),
                    if chosen { cyan } else { dim },
                )?;
            }
        }
        let console_width = if width >= 100 { (width / 4).min(46) } else { 0 };
        let available = width.saturating_sub(split + console_width + 1).max(1);
        let console_focused = self
            .editor
            .as_ref()
            .is_some_and(|e| e.mode == Input::Console);
        let details = if console_width == 0 && console_focused {
            self.console.panel()
        } else {
            self.details(selection)
        };
        if console_width > 0 {
            let panel = self.console.panel();
            for (i, line) in wrap(&panel, console_width - 1)
                .iter()
                .take(page)
                .enumerate()
            {
                row(
                    width - console_width,
                    2 + i,
                    console_width,
                    line,
                    if i == 0 { cyan } else { dim },
                )?;
            }
        }
        let lines = wrap(&details, available);
        let scroll = self.scroll.min(lines.len().saturating_sub(page));
        for (i, line) in lines.iter().skip(scroll).take(page).enumerate() {
            row(
                split,
                2 + i,
                available,
                line,
                if i == 0 && scroll == 0 { cyan } else { white },
            )?;
        }
        row(
            0,
            height.saturating_sub(3),
            width,
            &self.message,
            Color::Yellow,
        )?;
        if let Some(ed) = &self.editor {
            let prompt = match ed.mode {
                Input::Console if self.console.continuing() => "…",
                Input::Console => "kforth ›",
                Input::Plan(step) => FIELDS[step],
                Input::Profile => "Send goal to profile",
                Input::Body => "New body",
                Input::Example => "Example",
                Input::Search => "Search",
                Input::Save => "Publish reviewed body? Enter saves, Esc cancels",
            };
            let mut view = ed.text.clone();
            view.insert(ed.caret, '▏');
            let mut start = 0;
            while !view.is_empty()
                && start < ed.caret
                && unicode_width::UnicodeWidthStr::width(&view[start..ed.caret])
                    > width.saturating_sub(prompt.len() + 6)
            {
                start += view[start..].chars().next().unwrap().len_utf8();
            }
            row(
                0,
                height.saturating_sub(2),
                width,
                &format!("{prompt}  {}", &view[start..]),
                cyan,
            )?;
            row(
                0,
                height.saturating_sub(1),
                width,
                match ed.mode {
                    Input::Console => "Enter runs   ↑ previous   Esc browse",
                    Input::Plan(_) => "Enter next/save   Shift-Tab back   Esc cancel",
                    _ => "Enter accepts   Esc cancels",
                },
                dim,
            )?;
        } else {
            row(
                0,
                height.saturating_sub(2),
                width,
                if width < 72 {
                    "n plan   g AI   : REPL   ? keys   q quit"
                } else {
                    KEYS
                },
                cyan,
            )?;
            row(
                0,
                height.saturating_sub(1),
                width,
                "[ ] trace   c/b connections   a trial   d discard   s save   PgDn more",
                dim,
            )?;
        }
        drop(rows);
        self.scroll = scroll;
        out.flush()
    }
}

// Strip terminal controls, and measure columns rather than UTF-8 bytes.
fn clip(text: &str, width: usize) -> String {
    let mut used = 0;
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take_while(|c| {
            used += c.width().unwrap_or(0);
            used <= width
        })
        .collect()
}
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![];
    for line in text.lines() {
        let mut part = String::new();
        let mut used = 0;
        for c in line.chars().map(|c| if c.is_control() { ' ' } else { c }) {
            let n = c.width().unwrap_or(0);
            if used + n > width && !part.is_empty() {
                lines.push(std::mem::take(&mut part));
                used = 0;
            }
            part.push(c);
            used += n;
        }
        lines.push(part);
    }
    lines
}

pub(super) fn run(args: &[OsString]) -> Result<(), String> {
    let dir = match args {
        [] => Path::new("."),
        [flag, dir] if flag == "--project" && super::valid(dir) => Path::new(dir),
        _ => return Err("usage: kforth cockpit [--project DIR]".into()),
    };
    let mut ui = Ui::new(Review::open(dir)?);
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("cockpit needs an interactive terminal".into());
    }
    let io_error = |e: io::Error| e.to_string();
    terminal::enable_raw_mode().map_err(io_error)?;
    let _screen = Screen;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen, EnableBracketedPaste, Hide).map_err(io_error)?;
    loop {
        ui.collect_reply();
        ui.draw(&mut out).map_err(io_error)?;
        if ui.pending.is_some()
            && !event::poll(std::time::Duration::from_millis(150)).map_err(io_error)?
        {
            continue;
        }
        match event::read().map_err(io_error)? {
            Event::Paste(text) => ui.paste(&text),
            Event::Key(k) if k.kind != KeyEventKind::Release => match ui.key(k, dir) {
                Ok(false) => break,
                Err(e) => ui.message = e,
                Ok(true) => {}
            },
            _ => {}
        }
    }
    Ok(())
}
