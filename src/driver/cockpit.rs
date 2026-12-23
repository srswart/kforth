//! Native terminal frontend for the project review session.
mod panels;
mod workbench;
use crossterm::{
    SynchronizedUpdate,
    cursor::{Hide, MoveTo, Show},
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
        MouseEventKind,
    },
    execute, queue,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use kforth::repl::cockpit::{self, Entry, Example, GoalPlan, Review};
use panels::{Divider, Pane, Panels, page_rows};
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
            DisableMouseCapture,
            DisableBracketedPaste,
            Show,
            LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}

const KEYS: &str =
    "n plan   g generate   : console   e compare   / find   Tab filter   ? keys   q quit";
const HELP: &str = "Browse words\nn           Plan a word: name, effect, intent, vocabulary and examples\n:           Live project REPL (Enter runs, ↑ recalls, Esc browses)\n            Stack and storage persist between submissions. reset restores the active project.\n↑ / ↓       Select a word\n/           Search qualified names (empty clears)\nTab         Project → pending goals → all vocabulary\nc / b       Inspect direct callees / callers\nBackspace   Return from related words\nF6 / click  Focus a panel; Enter inspects a selected word\nMouse wheel  Scroll the panel under the pointer\nPgUp/PgDn   Page the focused panel (also while editing)\nAlt+← / →   Move a divider; or drag it with the mouse\n\nReview a body\ne           Run an expression on fresh saved and proposed states\n            Optional expected stack: 7 3 + => [ 10 ]\n            Compare a Buffer: expression => utf8 expected text\n[ / ]       Previous / next pre-instruction stop\ng           Generate for a pending goal (enter trusted profile to send)\np           Enter a replacement body for a project word\na           Try the checked proposal in this session\nd           Discard the proposal and return to saved\ns           Review save, then press Enter to publish\nr           Reopen the project (discard a draft first)\nEsc         Cancel input or close this help\nq           Leave the cockpit";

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
    panels: Panels,
    size: (usize, usize),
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
            panels: Panels::default(),
            size: (0, 0),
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
        self.panels.offsets[Pane::Inspector as usize] = 0;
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
        self.panels.focus = if mode == Input::Console {
            Pane::Console
        } else {
            Pane::Inspector
        };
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
        let top = &mut self.panels.offsets[Pane::Words as usize];
        let page = page_rows(self.size.1).max(1);
        *top = (*top).clamp(index.saturating_sub(page - 1), index);
        self.panels.offsets[Pane::Inspector as usize] = 0;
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
        self.panels.offsets[Pane::Inspector as usize] = 0;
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
        let focus = self.panels.focus;
        match k.code {
            PageDown | PageUp => {
                let page = page_rows(self.size.1).max(1) as isize;
                self.panels
                    .scroll(focus, if k.code == PageDown { page } else { -page });
                return Ok(true);
            }
            Left | Right if k.modifiers.contains(KeyModifiers::ALT) => {
                self.panels
                    .nudge(self.size.0, if k.code == Left { -3 } else { 3 });
                return Ok(true);
            }
            F(6) if self.editor.is_none() => {
                self.help = false;
                self.panels.focus = Pane::ALL[(focus as usize + 1) % Pane::ALL.len()];
                return Ok(true);
            }
            _ => {}
        }
        if let Some(ed) = &mut self.editor {
            match k.code {
                Esc => {
                    self.editor = None;
                    self.panels.focus = Pane::Inspector;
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
                            self.panels.offsets[Pane::Console as usize] = 0;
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
                            self.panels.offsets[Pane::Inspector as usize] = 0;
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
                            self.panels.offsets[Pane::Inspector as usize] = 0;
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
        if self.help && !matches!(k.code, Up | Down) {
            self.help = false;
            self.panels.offsets[Pane::Inspector as usize] = 0;
            return Ok(true);
        }
        let count = self.entries().len();
        match k.code {
            Char('q') | Esc => return Ok(false),
            Up | Down if focus != Pane::Words => {
                self.panels.scroll(focus, if k.code == Up { -1 } else { 1 })
            }
            Enter if focus == Pane::Words => self.panels.focus = Pane::Inspector,
            Up | Char('k') => self.select(self.selected.saturating_sub(1)),
            Down | Char('j') => self.select((self.selected + 1).min(count.saturating_sub(1))),
            Tab => {
                self.panels.focus = Pane::Words;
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
                self.panels.offsets[Pane::Inspector as usize] = 0;
                self.edit(Input::Plan(0), String::new());
            }
            Char(':') => {
                self.message.clear();
                self.edit(Input::Console, String::new());
            }
            Char('/') => self.edit(Input::Search, self.query.clone()),
            Char('?') => {
                self.panels.focus = Pane::Inspector;
                self.help = true;
                self.panels.offsets[Pane::Inspector as usize] = 0;
            }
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
                self.panels.offsets[Pane::Inspector as usize] = 0;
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
                let panels = self.panels;
                *self = Self::new(Review::open(dir)?);
                self.panels = panels;
                self.panels.offsets = [0; 3];
                self.panels.drag = None;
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
    fn mouse(&mut self, mouse: MouseEvent) {
        use MouseEventKind::*;
        let (width, height) = self.size;
        let (x, y) = (mouse.column as usize, mouse.row as usize);
        match mouse.kind {
            Up(MouseButton::Left) => {
                self.panels.drag = None;
                return;
            }
            Drag(MouseButton::Left) => {
                if let Some(divider) = self.panels.drag {
                    self.panels.resize(width, divider, x);
                }
                return;
            }
            _ => {}
        }
        if y < 1 || y > height.saturating_sub(4) {
            return;
        }
        let columns = self.panels.columns(width);
        if mouse.kind == Down(MouseButton::Left) {
            self.panels.drag = None;
            for (i, col) in columns.iter().enumerate().skip(1) {
                if x == col.left {
                    self.panels.drag = Some(if i == 1 {
                        Divider::Left
                    } else {
                        Divider::Right
                    });
                    return;
                }
            }
        }
        let Some(col) = columns.iter().find(|col| col.left < x && x < col.right) else {
            return;
        };
        match mouse.kind {
            ScrollUp => self.panels.scroll(col.pane, -3),
            ScrollDown => self.panels.scroll(col.pane, 3),
            Down(MouseButton::Left) if self.editor.is_none() && !self.help => {
                self.panels.focus = col.pane;
                if col.pane == Pane::Words && (2..2 + page_rows(height)).contains(&y) {
                    let i = self.panels.offsets[Pane::Words as usize] + y - 2;
                    if i < self.entries().len() {
                        self.select(i);
                    }
                }
            }
            _ => {}
        }
    }

    fn draw(&mut self, out: &mut impl Write) -> io::Result<()> {
        let (width, height) = terminal::size()?;
        let (width, height) = (usize::from(width), usize::from(height));
        self.size = (width, height);
        queue!(out, Hide, ResetColor, Clear(ClearType::All))?;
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
        if height < 7 || width < 12 {
            row(0, 0, width, "Enlarge terminal", Color::Yellow)?;
            return Ok(());
        }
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
        let filter = if self.related.is_some() {
            "related"
        } else {
            ["project", "pending goals", "all words"][self.filter]
        };
        let generating = self
            .pending
            .as_ref()
            .map(|p| format!("Generating {} · d cancels", p.name))
            .unwrap_or_default();
        row(
            0,
            0,
            width,
            &format!(
                " kforth  {generating}  {filter} · {} words  {}  {}",
                rows.len(),
                self.query,
                self.review.path.display()
            ),
            cyan,
        )?;
        let page = page_rows(height);
        let mut offsets = self.panels.offsets;
        let mut position = String::new();
        for col in self.panels.columns(width) {
            let pane = col.pane;
            let active = pane == self.panels.focus;
            let border = if active { cyan } else { Color::DarkGrey };
            let inner = col.inner();
            let title = clip(
                &format!(" {}{} ", if active { "▸ " } else { "" }, pane.name()),
                inner,
            );
            let line = "─".repeat(
                inner.saturating_sub(unicode_width::UnicodeWidthStr::width(title.as_str())),
            );
            let head = if col.left == 0 { "╭" } else { "┬" };
            let foot = if col.left == 0 { "╰" } else { "┴" };
            row(
                col.left,
                1,
                inner + 2,
                &format!("{head}{title}{line}╮"),
                border,
            )?;
            row(
                col.left,
                height.saturating_sub(4),
                inner + 2,
                &format!("{foot}{}╯", "─".repeat(inner)),
                border,
            )?;
            let lines = match pane {
                Pane::Inspector => wrap(&self.details(selection), inner.max(1)),
                Pane::Console => wrap(&self.console.panel(), inner.max(1)),
                Pane::Words => vec![],
            };
            let total = if pane == Pane::Words {
                rows.len()
            } else {
                lines.len()
            };
            let first = offsets[pane as usize].min(total.saturating_sub(page));
            offsets[pane as usize] = first;
            if active {
                position = format!(
                    "{} {}–{}/{}",
                    pane.name(),
                    (first + 1).min(total),
                    (first + page).min(total),
                    total
                );
            }
            for n in 0..page {
                let index = first + n;
                row(col.left, 2 + n, 1, "│", border)?;
                row(col.right, 2 + n, 1, "│", border)?;
                if pane == Pane::Words {
                    if let Some(e) = rows.get(index) {
                        let chosen = index == self.selected;
                        let marker = if chosen { "▸" } else { " " };
                        row(
                            col.left + 1,
                            2 + n,
                            inner,
                            &format!("{marker} {}  {}", e.name, e.state),
                            if chosen { cyan } else { dim },
                        )?;
                    }
                } else if let Some(text) = lines.get(index) {
                    row(
                        col.left + 1,
                        2 + n,
                        inner,
                        text,
                        if index == 0 { cyan } else { white },
                    )?;
                }
            }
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
        }
        self.panels.offsets = offsets;
        let hint = match self.editor.as_ref().map(|ed| ed.mode) {
            Some(Input::Console) => "Enter runs · ↑ recalls · PgUp/PgDn scroll · Esc browse",
            Some(Input::Plan(_)) => "Enter next/save · Shift-Tab back · Esc cancel",
            Some(_) => "Enter accepts · Esc cancels",
            None => "F6 focus · PgUp/PgDn scroll · drag or Alt←/→ resize",
        };
        let status = clip(&format!(" {mode} │ {position} │ {hint}"), width);
        let padding = width.saturating_sub(unicode_width::UnicodeWidthStr::width(status.as_str()));
        if height > 0 && width > 0 {
            queue!(
                out,
                MoveTo(0, (height - 1) as u16),
                SetBackgroundColor(Color::DarkBlue),
                SetForegroundColor(Color::White),
                Print(status),
                Print(" ".repeat(padding)),
                ResetColor
            )?;
        }
        Ok(())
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
    let mut out = io::BufWriter::new(io::stdout());
    execute!(
        out,
        EnterAlternateScreen,
        EnableBracketedPaste,
        EnableMouseCapture,
        Hide
    )
    .map_err(io_error)?;
    loop {
        ui.collect_reply();
        out.sync_update(|out| ui.draw(out))
            .and_then(|draw| draw)
            .map_err(io_error)?;
        if ui.pending.is_some()
            && !event::poll(std::time::Duration::from_millis(150)).map_err(io_error)?
        {
            continue;
        }
        let input = loop {
            let input = event::read().map_err(io_error)?;
            if !matches!(
                input,
                Event::Mouse(MouseEvent {
                    kind: MouseEventKind::Moved,
                    ..
                })
            ) || ui.pending.is_some()
            {
                break input;
            }
        };
        match input {
            Event::Mouse(mouse) => ui.mouse(mouse),
            Event::Resize(_, _) => ui.panels.drag = None,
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
