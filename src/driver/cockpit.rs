//! Native terminal frontend for the project review session.
mod panels;
mod planner;
mod workbench;
use super::provider::setup::Wizard;
use crossterm::{
    SynchronizedUpdate,
    cursor::{Hide, MoveTo, Show},
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
        MouseEventKind,
    },
    execute, queue,
    style::{Attribute, Print, ResetColor, SetAttribute},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use kforth::repl::cockpit::{self, Entry, Example, Review};
use panels::{Divider, Pane, Panels, page_rows};
use planner::{FIELDS, MODEL, Planner, REVIEW};
use std::{
    ffi::OsString,
    io::{self, IsTerminal, Write},
    path::Path,
};
use unicode_width::UnicodeWidthChar;
use workbench::Console;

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

const KEYS: &str = "n plan   g generate   : console   e compare   F2 models   / find   Tab filter   ? keys   q quit";
const HELP: &str = "Browse words\nF2          Set up project models and check key variables\nn           Plan a word: name, effect, intent, vocabulary and examples\n:           Live project REPL (Enter runs, ↑ recalls, Esc browses)\n            Stack and storage persist between submissions. reset restores the active project.\n↑ / ↓       Select a word\n/           Search qualified names (empty clears)\nTab         Project → pending goals → all vocabulary\nc / b       Inspect direct callees / callers\nBackspace   Return from related words\nF6 / click  Focus a panel; Enter inspects a selected word\nMouse wheel  Scroll the panel under the pointer\nPgUp/PgDn   Page the focused panel (also while editing)\nAlt+← / →   Move a divider; or drag it with the mouse\n\nReview a body\ne           Run an expression on fresh saved and proposed states\n            Optional expected stack: 7 3 + => [ 10 ]\n            Compare a Buffer: expression => utf8 expected text\n[ / ]       Previous / next pre-instruction stop\ng           Choose a project model and review the public request\np           Enter a replacement body for a project word\na           Try the checked proposal in this session\nd           Discard the proposal and return to saved\ns           Review save, then press Enter to publish\nr           Reopen the project (discard a draft first)\nEsc         Cancel input or close this help\nq           Leave the cockpit";

#[derive(Clone, Copy, PartialEq)]
enum Input {
    Search,
    Plan(usize),
    Console,
    Example,
    Body,
    Profile,
    Request,
    Setup,
    Save,
}
impl Input {
    fn profile_list(self) -> bool {
        matches!(self, Self::Plan(MODEL) | Self::Profile)
    }
}

// Form labels and the editable value occupy the first two rows inside the panel.
const FORM_ROWS_START: usize = 4;

struct Editor {
    mode: Input,
    text: String,
    caret: usize,
}
impl Editor {
    fn visible(&self, width: usize) -> String {
        let mut used = 1;
        let mut start = self.caret;
        for (i, ch) in self.text[..self.caret].char_indices().rev() {
            used += ch.width().unwrap_or(0);
            if used > width {
                break;
            }
            start = i;
        }
        format!(
            "{}▏{}",
            &self.text[start..self.caret],
            &self.text[self.caret..]
        )
    }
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
    plan: Planner,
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
    setup: Option<(Wizard, Option<Editor>)>,
}

impl Ui {
    fn new(review: Review) -> Self {
        Self {
            review,
            plan: Planner::default(),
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
            setup: None,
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
    fn form(&self) -> bool {
        matches!(
            self.editor.as_ref().map(|ed| ed.mode),
            Some(Input::Plan(_) | Input::Profile | Input::Request | Input::Setup)
        )
    }

    fn page(&self, height: usize) -> usize {
        page_rows(height).saturating_sub(if self.form() { 2 } else { 0 })
    }

    fn columns(&self, width: usize) -> Vec<panels::Column> {
        if self.form() {
            vec![panels::Column {
                pane: Pane::Inspector,
                left: 0,
                right: width.saturating_sub(1),
            }]
        } else {
            self.panels.columns(width)
        }
    }

    fn plan_step(&mut self, step: usize) {
        let text = if step == REVIEW {
            String::new()
        } else {
            self.plan.field(step).clone()
        };
        self.open_form(Input::Plan(step), text);
    }

    fn open_form(&mut self, mode: Input, text: String) {
        self.edit(mode, text);
        self.panels.offsets[Pane::Inspector as usize] = 0;
        if mode.profile_list() {
            self.reveal_profile();
        }
        self.message.clear();
    }

    fn request_view(&mut self, name: &str, mode: Input) -> Result<(), String> {
        self.public_fields = self.review.request(name)?.public_fields()?;
        let profile = self.plan.selection(&self.plan.profile, false);
        self.open_form(mode, profile);
        Ok(())
    }

    fn reveal_profile(&mut self) {
        let Some(ed) = &self.editor else { return };
        let offline = ed.mode == Input::Plan(MODEL);
        if let Some(i) = self
            .plan
            .choices(offline)
            .position(|(name, _)| name == ed.text)
        {
            let page = self.page(self.size.1).max(1);
            let top = &mut self.panels.offsets[Pane::Inspector as usize];
            *top = (*top).clamp(i.saturating_sub(page - 1), i);
        }
    }

    fn leave_setup(&mut self, dir: &Path) {
        let Some((wizard, previous)) = self.setup.take() else {
            return;
        };
        self.plan.load_profiles(dir);
        self.editor = previous;
        self.panels.offsets[Pane::Inspector as usize] = 0;
        self.message.clear();
        if let Some(ed) = &mut self.editor {
            ed.text = self.plan.selection(
                wizard.saved_profile().unwrap_or(&ed.text),
                ed.mode == Input::Plan(MODEL),
            );
            ed.caret = ed.text.len();
            self.reveal_profile();
        }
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
        if matches!(ed.mode, Input::Save | Input::Request | Input::Plan(REVIEW)) {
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
            F(2) if self.editor.as_ref().is_none_or(|e| e.mode.profile_list()) => {
                self.setup = Some((Wizard::new(1234), self.editor.take()));
                self.open_form(Input::Setup, String::new());
                return Ok(true);
            }
            PageDown | PageUp => {
                let page = self.page(self.size.1).max(1) as isize;
                self.panels
                    .scroll(focus, if k.code == PageDown { page } else { -page });
                return Ok(true);
            }
            Left | Right if !self.form() && k.modifiers.contains(KeyModifiers::ALT) => {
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
                Esc if ed.mode == Input::Setup => self.leave_setup(dir),
                Enter if ed.mode == Input::Setup => {
                    let wizard = &mut self.setup.as_mut().unwrap().0;
                    let initial_step = wizard.prompt();
                    match wizard.enter(dir, &ed.text) {
                        Ok(true) => self.leave_setup(dir),
                        Ok(false) => {
                            let next = wizard.initial();
                            self.open_form(Input::Setup, next);
                        }
                        Err(error) => {
                            if initial_step != wizard.prompt() {
                                let next = wizard.initial();
                                self.open_form(Input::Setup, next);
                            }
                            return Err(error);
                        }
                    }
                }
                Up | Down if ed.mode == Input::Setup => {
                    let menu = self.setup.as_ref().unwrap().0.menu();
                    if !menu.is_empty() {
                        let i = menu.iter().position(|(value, _)| value == &ed.text);
                        let next = if k.code == Down {
                            i.map_or(0, |i| (i + 1) % menu.len())
                        } else {
                            i.map_or(menu.len() - 1, |i| (i + menu.len() - 1) % menu.len())
                        };
                        ed.text = menu[next].0.clone();
                        ed.caret = ed.text.len();
                        let rows = self.page(self.size.1).max(1);
                        let top = &mut self.panels.offsets[Pane::Inspector as usize];
                        *top = (*top).clamp(next.saturating_sub(rows - 1), next);
                    }
                }
                Esc | BackTab | Tab if ed.mode == Input::Request => {
                    let profile = ed.text.clone();
                    self.open_form(Input::Profile, profile);
                }
                Char('r')
                    if ed.mode.profile_list() && k.modifiers.contains(KeyModifiers::CONTROL) =>
                {
                    self.plan.load_profiles(dir);
                    let mode = ed.mode;
                    let selection = self.plan.selection(&ed.text, mode == Input::Plan(MODEL));
                    self.open_form(mode, selection);
                }
                Esc => {
                    self.editor = None;
                    self.panels.focus = Pane::Inspector;
                }
                Enter | Tab | BackTab if matches!(ed.mode, Input::Plan(_)) => {
                    let Input::Plan(step) = ed.mode else {
                        unreachable!()
                    };
                    if step < REVIEW {
                        *self.plan.field(step) = ed.text.clone();
                    }
                    if k.code == BackTab {
                        self.plan_step(step.saturating_sub(1));
                    } else if step < REVIEW {
                        self.plan.finish_field(step)?;
                        self.plan_step(step + 1);
                    } else if k.code == Enter {
                        self.review.plan(&self.plan.goal)?;
                        let name = self.plan.goal.name.clone();
                        self.editor = None;
                        self.focus_word(&name, 1);
                        self.example.clone_from(&self.plan.comparison);
                        self.console = Console::default();
                        if self.plan.profile.is_empty() {
                            self.message =
                                format!("Planned {name} · g generates · n plans another");
                        } else {
                            self.request_view(&name, Input::Request)?;
                            self.message = format!("Planned {name} · request ready for review");
                        }
                    }
                }
                Up | Down if matches!(ed.mode, Input::Plan(1 | MODEL) | Input::Profile) => {
                    ed.text = if ed.mode == Input::Plan(1) {
                        self.plan.next_effect(&ed.text, k.code == Down)
                    } else {
                        self.plan.next_profile(
                            &ed.text,
                            k.code == Down,
                            ed.mode == Input::Plan(MODEL),
                        )
                    };
                    ed.caret = ed.text.len();
                    if ed.mode.profile_list() {
                        self.reveal_profile();
                    }
                    self.message.clear();
                }
                Up if ed.mode == Input::Console => {
                    ed.text.clone_from(&self.console.last);
                    ed.caret = ed.text.len();
                }
                Enter => {
                    if ed.mode == Input::Profile {
                        self.plan.check_profile(ed.text.trim())?;
                        let profile = ed.text.trim().to_string();
                        self.open_form(Input::Request, profile);
                        return Ok(true);
                    }
                    let ed = self.editor.take().unwrap();
                    match ed.mode {
                        Input::Plan(_) | Input::Profile | Input::Setup => {
                            unreachable!("handled by form navigation")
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
                        Input::Request => {
                            let name = self
                                .entries()
                                .get(self.selected)
                                .ok_or("select a goal")?
                                .name
                                .clone();
                            let started = std::time::Instant::now();
                            self.plan.profile = ed.text.trim().to_owned();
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
                _ if matches!(ed.mode, Input::Save | Input::Request | Input::Plan(REVIEW)) => {}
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
                self.plan = Planner::default();
                self.plan.load_profiles(dir);
                self.message.clear();
                self.panels.offsets[Pane::Inspector as usize] = 0;
                self.panels.drag = None;
                self.plan_step(0);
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
                let name = self.entries()[self.selected].name.clone();
                self.plan.load_profiles(dir);
                self.request_view(&name, Input::Profile)?;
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
        if let Some(ed) = &self.editor {
            match ed.mode {
                Input::Setup => return self.setup.as_ref().unwrap().0.body(),
                Input::Plan(MODEL) | Input::Profile => return self.plan.config_hint.clone(),
                Input::Plan(step) => return self.plan.guide(step, &ed.text),
                Input::Request => return format!("Public goal fields\n{}", self.public_fields),
                _ => {}
            }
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
        let columns = self.columns(width);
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
        if mouse.kind == Down(MouseButton::Left)
            && let Some(ed) = &mut self.editor
        {
            if ed.mode == Input::Request && (2..FORM_ROWS_START).contains(&y) {
                let profile = ed.text.clone();
                self.open_form(Input::Profile, profile);
                return;
            }
            if ed.mode == Input::Setup && (FORM_ROWS_START..height.saturating_sub(4)).contains(&y) {
                let i = self.panels.offsets[Pane::Inspector as usize] + y - FORM_ROWS_START;
                if let Some((value, _)) = self.setup.as_ref().unwrap().0.menu().get(i) {
                    ed.text = value.clone();
                    ed.caret = ed.text.len();
                }
                return;
            }
            if ed.mode.profile_list() && (FORM_ROWS_START..height.saturating_sub(4)).contains(&y) {
                let index = self.panels.offsets[Pane::Inspector as usize] + y - FORM_ROWS_START;
                if let Some((name, _)) = self.plan.choices(ed.mode == Input::Plan(MODEL)).nth(index)
                {
                    ed.text = name.to_string();
                    ed.caret = ed.text.len();
                    self.message.clear();
                }
                return;
            }
        }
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
            |x: usize, y: usize, limit: usize, text: &str, style: Attribute| -> io::Result<()> {
                if y < height && x < width {
                    queue!(
                        out,
                        MoveTo(x as u16, y as u16),
                        SetAttribute(style),
                        Print(clip(text, limit.min(width - x))),
                        SetAttribute(Attribute::Reset)
                    )?;
                }
                Ok(())
            };
        if height < (if self.form() { 9 } else { 7 }) || width < 12 {
            row(0, 0, width, "Enlarge terminal", Attribute::Bold)?;
            return Ok(());
        }
        let heading = Attribute::Bold;
        let normal = Attribute::Reset;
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
            heading,
        )?;
        let form = self.editor.as_ref().filter(|_| self.form());
        let page = self.page(height);
        let mut offsets = self.panels.offsets;
        let mut position = String::new();
        for col in self.columns(width) {
            let pane = col.pane;
            let active = pane == self.panels.focus;
            let border = if active { heading } else { normal };
            let inner = col.inner();
            let pane_title = match form.map(|e| e.mode) {
                Some(Input::Plan(step)) => {
                    format!("Plan a word · {} of {}", step + 1, FIELDS.len())
                }
                Some(Input::Setup) => "Set up project models".into(),
                Some(Input::Profile) => "Choose a model".into(),
                Some(Input::Request) => "Review model request".into(),
                _ => pane.name().into(),
            };
            let title = clip(
                &format!(" {}{} ", if active { "▸ " } else { "" }, pane_title),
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
            let mut first_row = 2;
            if let Some(ed) = form {
                let (label, show_input) = match ed.mode {
                    Input::Setup => (self.setup.as_ref().unwrap().0.prompt(), true),
                    Input::Plan(step) => (FIELDS[step], step != REVIEW),
                    Input::Request => ("Change model · click or Tab", false),
                    _ => ("Choose a project profile", true),
                };
                for y in 2..4.min(height - 3) {
                    row(col.left, y, 1, "│", border)?;
                    row(col.right, y, 1, "│", border)?;
                }
                row(2, 2, inner.saturating_sub(1), label, heading)?;
                if show_input && height > 7 {
                    let placeholder = if matches!(ed.mode, Input::Plan(MODEL)) && ed.text.is_empty()
                    {
                        "  Plan only"
                    } else {
                        ""
                    };
                    row(
                        2,
                        3,
                        inner.saturating_sub(1),
                        &format!("› {}{placeholder}", ed.visible(inner.saturating_sub(4))),
                        Attribute::Reverse,
                    )?;
                }
                if ed.mode == Input::Request {
                    let model = self.plan.model_id(&ed.text).unwrap_or_default();
                    row(
                        2,
                        3,
                        inner.saturating_sub(1),
                        &format!("{}   {model}", ed.text),
                        Attribute::Reverse,
                    )?;
                }
                first_row = FORM_ROWS_START;
            }
            let inset = usize::from(form.is_some());
            let text_width = inner.saturating_sub(2 * inset).max(1);
            let lines = match pane {
                Pane::Inspector => wrap(&self.details(selection), text_width, form.is_some()),
                Pane::Console => wrap(&self.console.panel(), text_width, false),
                Pane::Words => vec![],
            };
            let setup_choices = self
                .setup
                .as_ref()
                .map(|(w, _)| w.menu())
                .unwrap_or_default();
            let choices: Vec<_> = form
                .filter(|e| e.mode.profile_list())
                .into_iter()
                .flat_map(|e| self.plan.choices(e.mode == Input::Plan(MODEL)))
                .chain(setup_choices.iter().map(|(v, l)| (v.as_str(), l.as_str())))
                .collect();
            let total = if pane == Pane::Words {
                rows.len()
            } else {
                choices.len() + lines.len()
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
                row(col.left, first_row + n, 1, "│", border)?;
                row(col.right, first_row + n, 1, "│", border)?;
                if pane == Pane::Words {
                    if let Some(e) = rows.get(index) {
                        let chosen = index == self.selected;
                        let marker = if chosen { "▸" } else { " " };
                        row(
                            col.left + 1,
                            first_row + n,
                            inner,
                            &format!("{marker} {}  {}", e.name, e.state),
                            if chosen { Attribute::Reverse } else { normal },
                        )?;
                    }
                } else if let Some(&(name, model)) = choices.get(index) {
                    let chosen = form.is_some_and(|e| e.text == name);
                    let mark = if chosen { "▸" } else { " " };
                    let label = if name.is_empty() {
                        format!("{mark} Plan only")
                    } else {
                        format!("{mark} {name}   {model}")
                    };
                    row(
                        col.left + 2,
                        first_row + n,
                        text_width,
                        &label,
                        if chosen { Attribute::Reverse } else { normal },
                    )?;
                } else if let Some(text) = lines.get(index - choices.len()) {
                    row(
                        col.left + 1 + inset,
                        first_row + n,
                        text_width,
                        text,
                        if index == 0 { heading } else { normal },
                    )?;
                }
            }
        }
        row(
            0,
            height.saturating_sub(3),
            width,
            &self.message,
            Attribute::Bold,
        )?;
        if let Some(ed) = form {
            let hint = match ed.mode {
                Input::Setup => "Enter continues · PgDn scrolls · Esc closes",
                Input::Profile if !self.plan.config_hint.is_empty() => {
                    "F2 setup · Ctrl-R reload · Esc back"
                }
                Input::Profile => "↑/↓ or click · Enter reviews · F2 setup",
                Input::Request => "Enter sends · Tab changes model · Esc back",
                Input::Plan(MODEL) => "↑/↓ or click · Tab next · F2 setup · Shift-Tab back",
                Input::Plan(REVIEW) => "Enter saves · Shift-Tab back · Esc cancels",
                _ => "Tab/Enter next · Shift-Tab back · Esc cancels",
            };
            row(0, height - 2, width, hint, heading)?;
        } else if let Some(ed) = &self.editor {
            let prompt = match ed.mode {
                Input::Console if self.console.continuing() => "…",
                Input::Console => "kforth ›",
                Input::Plan(step) => FIELDS[step],
                Input::Setup | Input::Profile | Input::Request => "Model",
                Input::Body => "New body",
                Input::Example => "Example",
                Input::Search => "Search",
                Input::Save => "Publish reviewed body? Enter saves, Esc cancels",
            };
            row(
                0,
                height.saturating_sub(2),
                width,
                &format!(
                    "{prompt}  {}",
                    ed.visible(width.saturating_sub(prompt.len() + 3))
                ),
                heading,
            )?;
        } else {
            row(
                0,
                height.saturating_sub(2),
                width,
                if width < 72 {
                    "n plan   g AI   F2 models   : REPL   ? keys   q quit"
                } else {
                    KEYS
                },
                heading,
            )?;
        }
        self.panels.offsets = offsets;
        let hint = match self.editor.as_ref().map(|ed| ed.mode) {
            Some(Input::Console) => "Enter runs · ↑ recalls · PgUp/PgDn scroll · Esc browse",
            Some(Input::Plan(_) | Input::Profile | Input::Request | Input::Setup) => {
                "PgUp/PgDn scroll"
            }
            Some(_) => "Enter accepts · Esc cancels",
            None => "F6 focus · PgUp/PgDn scroll · drag or Alt←/→ resize",
        };
        let status = clip(&format!(" {mode} │ {position} │ {hint}"), width);
        let padding = width.saturating_sub(unicode_width::UnicodeWidthStr::width(status.as_str()));
        if height > 0 && width > 0 {
            queue!(
                out,
                MoveTo(0, (height - 1) as u16),
                SetAttribute(Attribute::Reverse),
                Print(status),
                Print(" ".repeat(padding)),
                SetAttribute(Attribute::Reset)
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
fn wrap(text: &str, width: usize, word_breaks: bool) -> Vec<String> {
    let mut lines = vec![];
    for line in text.lines() {
        let mut part = String::new();
        let mut used = 0;
        for c in line.chars().map(|c| if c.is_control() { ' ' } else { c }) {
            let n = c.width().unwrap_or(0);
            if used + n > width && !part.is_empty() {
                // Keep prose words together. Long identifiers still wrap by columns.
                let tail = if word_breaks && !c.is_whitespace() {
                    part.rfind(' ')
                        .filter(|i| !part[..*i].trim().is_empty())
                        .map(|i| part.split_off(i + 1))
                        .unwrap_or_default()
                } else {
                    String::new()
                };
                lines.push(std::mem::replace(&mut part, tail));
                used = unicode_width::UnicodeWidthStr::width(part.as_str());
                if word_breaks && c == ' ' {
                    continue;
                }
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
            Event::Resize(w, h) => {
                ui.size = (usize::from(w), usize::from(h));
                ui.panels.drag = None;
                if ui.editor.as_ref().is_some_and(|ed| ed.mode.profile_list()) {
                    ui.reveal_profile();
                }
            }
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
