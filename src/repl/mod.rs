//! Stateful interactive checking and execution for both the CLI and WebAssembly.
#[cfg(not(target_arch = "wasm32"))]
pub mod cockpit;
mod goals;
use crate::bindings::ui::{Controls, Event, Handler, View, check_point};
use crate::{
    bindings::Image,
    checker,
    runtime::{self, Value},
    syntax::{self, Declaration, Token, Type},
};
use std::{fmt::Write, rc::Rc};

const STACK_LIMIT: usize = 1024;
const IMAGE_LIMIT: usize = 8 * 1024 * 1024;

pub const MAX_INPUT: usize = 64 * 1024;
const HELP: &str = "Enter expressions or define a word with : square ( i32 -- i32 ) dup * ;\n.s   Show the stack\nwords   List words\nsee NAME   Inspect a word\nclear   Empty the stack\ngoals   List pending and accepted goals\nsolve NAME   Search offline\nreset   Start over\nhelp   Show commands";

#[derive(Default, Clone)]
pub struct Session {
    drafts: std::collections::BTreeMap<String, goals::Draft>,
    origins: std::collections::BTreeMap<String, String>,
    solved_ranges: Vec<(crate::Span, String)>,
    definitions: String,
    words: Vec<WordInfo>,
    named_types: Vec<(String, Type)>,
    enum_labels: std::collections::BTreeMap<String, Vec<String>>,
    hidden_modules: std::collections::BTreeSet<String>,
    scopes: syntax::Namespaces,
    fields: Vec<WordInfo>,
    stack: Vec<Value>,
    pending: String,
    output: String,
    storage: runtime::Store,
    view: View,
    captures: checker::Captures,
}

#[derive(Clone)]
pub struct WordInfo {
    pub name: String,
    pub effect: String,
    pub detail: String,
    pub user: bool,
    pub library: bool,
    pub kind: &'static str,
    pub declaration: Option<Declaration>,
}

impl WordInfo {
    fn effect(word: &checker::Word<'_>) -> String {
        Self::format_effect(word.inputs.iter().map(|v| v.ty), word.output.map(|v| v.ty))
    }

    fn format_effect(inputs: impl Iterator<Item = Type>, output: Option<Type>) -> String {
        inputs
            .map(|ty| ty.to_string())
            .chain(std::iter::once("--".into()))
            .chain(output.map(|ty| ty.to_string()))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn definition(word: &checker::Word<'_>, definition: &str, source: &str) -> Self {
        let effect = Self::effect(word);
        let location = |span: &crate::Span| {
            let (line, col) = crate::coordinates(source, span.start);
            format!("{line}:{col}")
        };
        use checker::Origin;
        let (kind, detail) = match &word.origin {
            Origin::Generic(_) => (
                "generic",
                format!("Generic {} ( {effect} )\n{definition}", word.path),
            ),
            Origin::Instance | Origin::Quotation => unreachable!("private quotation in dictionary"),
            Origin::Computed(n) => (
                "constant",
                format!("Computed constant {} = {n}\n{definition}", word.path),
            ),
            Origin::Compiler(depth) => (
                "compiler",
                format!("Compiler word at expansion depth {depth}\n{definition}"),
            ),
            Origin::Sequence(item) if word.output.unwrap().ty.is_map() => (
                "map",
                format!("Map {} of {item} ( {effect} )\n{definition}", word.path),
            ),
            Origin::Sequence(item) => (
                "sequence",
                format!(
                    "Sequence {} of {item} ( {effect} )\n{definition}",
                    word.path
                ),
            ),
            Origin::Enum(_) => ("enum", definition.into()),
            Origin::Record(_) => (
                "record",
                format!("Record {} ( {effect} )\n{definition}", word.path),
            ),
            Origin::Source => ("word", definition.into()),
            Origin::Library => ("library", format!("\\ standard.kf\n{definition}")),
            Origin::Template(spec) => (
                "template",
                format!("Template at {}\n{definition}", location(&spec.site)),
            ),
            Origin::Generated {
                template,
                definition: site,
                invocation,
                values,
                ..
            } => {
                let value = values
                    .iter()
                    .map(|(name, n)| match n {
                        checker::Captured::Integer(n) if name.is_empty() => n.to_string(),
                        checker::Captured::Integer(n) => format!("{name}={n}"),
                        checker::Captured::Code(site) => {
                            format!("{name}=code at {}", location(site))
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                (
                    "generated",
                    format!(
                        "Generated {} ( {effect} )\nFrom {template} at {}\nCaptured {value} at {}\n{definition}",
                        word.path,
                        location(site),
                        location(invocation)
                    ),
                )
            }
        };
        let library = matches!(word.origin, Origin::Library);
        Self {
            name: word.path.clone(),
            declaration: word.declaration,
            effect,
            detail,
            kind,
            user: !library,
            library,
        }
    }
}

fn images(stack: &[Value]) -> impl DoubleEndedIterator<Item = &Image> {
    stack.iter().filter_map(|value| match value {
        Value::Image(image) => Some(image.as_ref()),
        _ => None,
    })
}

fn check_pixels(stack: &[Value], incoming: usize) -> Result<(), &'static str> {
    runtime::leaves(stack)
        .filter_map(|v| match v {
            Value::Image(img) => Some(img.as_ref()),
            _ => None,
        })
        .try_fold(
            IMAGE_LIMIT.checked_sub(incoming).ok_or("image too large")?,
            |left, image| {
                left.checked_sub(image.pixels().len())
                    .ok_or("stack images exceed 8 MiB")
            },
        )?;
    Ok(())
}

/// A detached view of one declaration or stack owner. A vacant cell has
/// no length. A zero-byte buffer has length zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageInfo {
    pub name: String,
    pub kind: &'static str,
    pub value: Option<i32>,
    pub length: Option<i32>,
    pub preview: Vec<u8>,
}

impl StorageInfo {
    fn integer(name: String, kind: &'static str, value: i32) -> Self {
        Self {
            name,
            kind,
            value: Some(value),
            length: None,
            preview: Vec::new(),
        }
    }

    fn buffer(name: String, kind: &'static str, buffer: Option<&runtime::storage::Buffer>) -> Self {
        Self {
            name,
            kind,
            value: None,
            length: buffer.map(|b| b.len()),
            preview: buffer.map(|b| b.preview()).unwrap_or_default(),
        }
    }
}

pub(crate) fn storage_entries<'a>(
    storage: &'a runtime::Store,
    declarations: impl Iterator<Item = (&'a str, Declaration)> + 'a,
) -> impl Iterator<Item = StorageInfo> + 'a {
    let mut cells = storage.cells.iter();
    let mut buffers = storage.buffers.iter();
    declarations.map(move |(name, decl)| {
        let name = name.to_owned();
        match decl {
            Declaration::Constant(n) => StorageInfo::integer(name, "constant i32", n),
            Declaration::Variable(_) => {
                StorageInfo::integer(name, "Cell<i32>", *cells.next().unwrap())
            }
            Declaration::Buffer(_) => {
                StorageInfo::buffer(name, "Cell<Buffer>", buffers.next().unwrap().as_ref())
            }
        }
    })
}

impl Session {
    /// Only committed values are visible. No handles or addresses leave the session.
    pub fn storage(&self) -> Vec<StorageInfo> {
        let declarations = storage_entries(
            &self.storage,
            self.words
                .iter()
                .filter_map(|word| Some((word.name.as_str(), word.declaration?))),
        );
        let owners = self.stack.iter().enumerate().filter_map(|(i, v)| match v {
            Value::Buffer(b) => Some(StorageInfo::buffer(
                format!("Stack {}", i + 1),
                "Buffer",
                Some(b),
            )),
            _ => None,
        });
        declarations
            .filter(|row| self.scopes.visible(&row.name))
            .chain(owners)
            .collect()
    }

    /// Take program text once, before the next submission replaces it.
    pub fn take_output(&mut self) -> String {
        std::mem::take(&mut self.output)
    }

    /// The highest committed image, including under scalar results.
    pub fn preview(&self) -> Option<&Image> {
        images(&self.stack).next_back()
    }

    /// Check before the host allocates a transfer buffer. An import is one
    /// submission, so its only work charge is the new owner's pixel data.
    pub fn check_image(
        &self,
        width: usize,
        height: usize,
        size: usize,
    ) -> Result<(), &'static str> {
        if self.continuing() {
            return Err("finish the pending definition or expression before importing an image");
        }
        if self.stack.len() >= STACK_LIMIT {
            return Err("stack exceeds 1024 values");
        }
        if Image::byte_len(width, height)? != size {
            return Err("RGBA byte length does not match image dimensions");
        }
        if size > runtime::IMAGE_WORK_LIMIT {
            return Err("image work budget exceeded");
        }
        check_pixels(&self.stack, size)
    }

    pub fn push_image(
        &mut self,
        width: usize,
        height: usize,
        rgba: Vec<u8>,
    ) -> Result<String, String> {
        self.output.clear();
        self.check_image(width, height, rgba.len())?;
        let image = Image::new(width, height, rgba)?;
        self.stack.push(Value::Image(Rc::new(image)));
        Ok(self.display())
    }

    /// Bottom to top. Text values include quotes so empty strings remain visible.
    pub fn stack(&self) -> impl Iterator<Item = (Type, String)> {
        self.stack.iter().map(|v| (v.ty(), self.describe(v)))
    }

    fn describe(&self, v: &Value) -> String {
        match v {
            Value::Map(ty, map) => format!("{}({}/{})", ty.name(), map.items.len(), map.capacity),
            Value::Sequence(ty, seq) => {
                format!("{}({}/{})", ty.name(), seq.items.len(), seq.capacity)
            }
            Value::Optional(t, value) => {
                let ty = Type::Optional(*t);
                value.as_deref().map_or_else(
                    || format!("{ty}.None"),
                    |v| format!("{ty}.Some({})", self.describe(v)),
                )
            }
            Value::Record(r, fields) if self.enum_labels.contains_key(r.name()) => {
                let Value::Int(tag) = fields[0] else {
                    unreachable!("checked enum tag")
                };
                let label = &self.enum_labels[r.name()][tag as usize];
                let payload = fields
                    .get(1)
                    .map_or(String::new(), |v| format!("({})", self.describe(v)));
                format!("{}.{label}{payload}", r.name())
            }
            Value::Record(r, fields) => format!(
                "{}({})",
                r.name(),
                fields
                    .iter()
                    .map(|f| self.describe(f))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Value::Int(n) => n.to_string(),
            Value::Token { target, .. } => {
                let word = &self.words[*target];
                format!("' {} ( {} )", word.name, word.effect)
            }
            Value::Buffer(b) => format!("Buffer({} bytes)", b.len()),
            Value::BufferCell(slot) => match &self.storage.buffers[*slot] {
                Some(b) => format!("Cell(Buffer({} bytes))", b.len()),
                None => "Cell(empty)".into(),
            },
            Value::Cell(slot) => format!("Cell({})", self.storage.cells[*slot]),
            Value::Text(s) => format!("{s:?}"),
            Value::Owned(s) => format!("{s:?}"),
            Value::Image(img) => format!("Image({}×{}, RGBA8)", img.width(), img.height()),
            Value::Handle(_) | Value::Port(_) | Value::Task(_) | Value::Reference(_) => {
                unreachable!()
            }
        }
    }

    fn display(&self) -> String {
        let mut text = String::from("[");
        for (i, (ty, v)) in self.stack().enumerate() {
            if i > 0 {
                text.push(',');
            }
            if ty == Type::String {
                write!(text, " String({v})").unwrap();
            } else {
                write!(text, " {v}").unwrap();
            }
        }
        text.push_str(" ]");
        text
    }

    pub fn words(&self) -> impl Iterator<Item = WordInfo> {
        self.words
            .iter()
            .cloned()
            .chain(self.fields.iter().cloned())
            .filter(|w| self.scopes.visible(&w.name))
            .chain(
                checker::library_words()
                    .map(|(word, source)| WordInfo::definition(word, source, source)),
            )
            .chain(
                [
                    ("module:", "syntax", "Start a namespace. End it with ;module and mark public definitions with pub."),
                    ("use:", "syntax", "Import a module. Call a particular word as Module::word."),
                    ("generic:", "syntax", "Use T, U and V in a signature. Each call checks the body for its concrete input types."),
                    ("map:", "syntax", "Declare map: Scores i32 ; then use Scores.put, Scores.has?, Scores.get, Scores.remove, Scores.key-at and Scores.capacity."),
                    ("sequence:", "syntax", "Declare sequence: Labels Label ; then use Labels, Labels.push, Labels.pop and Labels.capacity."),
                    ("record:", "syntax", "Define named fields with record: Point ( x i32 y i32 ) ; then use Point, Point.x or Point.*."),
                    ("compiler:", "syntax", "Build a checked compiler word. Use literal N and postpone NAME to insert instructions in a definition."),
                    ("captures(", "syntax", "Bind named integers or code in declaration order. End the list with ) before the effect."),
                    ("code(", "syntax", "Declare the stack effect of a { quotation }. Use splice NAME to call it at runtime."),
                    (
                        "define:",
                        "syntax",
                        "Define a checked template with param or named captures( ... ) and a stack effect.",
                    ),
                    (
                        "make",
                        "syntax",
                        "Use 2 make adder add-2 to generate a word from an earlier template.",
                    ),
                    (
                        "[",
                        "syntax",
                        "Compute on an empty stack. Close with ] and use constant or make.",
                    ),
                    (
                        "'",
                        "-- xt",
                        "Quote the next user word. Use execute to call it.",
                    ),
                    (
                        "if",
                        "i32 --",
                        "Run the first arm for a nonzero flag. Close with THEN.",
                    ),
                    ("else", "--", "Begin the optional arm for a zero flag."),
                    (
                        "then",
                        "--",
                        "End IF. Both paths must agree on stack types and live loans.",
                    ),
                    (
                        "begin",
                        "--",
                        "Start a loop. Finish with WHILE … REPEAT or UNTIL.",
                    ),
                    (
                        "while",
                        "i32 --",
                        "Continue on nonzero. Zero skips to after REPEAT.",
                    ),
                    (
                        "repeat",
                        "--",
                        "Return to BEGIN with both stack shapes restored.",
                    ),
                    (
                        "until",
                        "i32 --",
                        "Repeat from BEGIN on zero. Exit on any nonzero flag.",
                    ),
                ]
                .into_iter()
                .map(|(name, effect, detail)| WordInfo {
                    name: name.into(),
                    effect: effect.into(),
                    detail: detail.into(),
                    user: false,
                    library: false,
                    kind: "builtin",
                    declaration: None,
                }),
            )
            .chain(primitives())
    }
}

fn primitives() -> impl Iterator<Item = WordInfo> {
    checker::primitives().map(|(name, effect, detail)| WordInfo {
        name: name.into(),
        effect,
        detail: detail.into(),
        user: false,
        library: false,
        kind: "builtin",
        declaration: None,
    })
}

impl Session {
    /// Host capabilities survive a reset. Text and registrations belong to a session.
    pub fn set_controls(&mut self, controls: Controls) {
        self.view.set_controls(controls);
    }

    pub fn view(&self) -> &View {
        &self.view
    }

    fn fresh(&self) -> Self {
        Self {
            view: self.view.fresh(),
            ..Self::default()
        }
    }

    /// Deliver plain event data to the registered dictionary slot. The checker
    /// guarantees that execute consumes the whole temporary suffix.
    pub fn deliver(&mut self, input: Event) -> Result<String, String> {
        self.output.clear();
        let event = match input {
            Event::Click => {
                self.view.require(syntax::Element::Button)?;
                Handler::Click
            }
            Event::Point(x, y) => {
                self.view.require(syntax::Element::Canvas)?;
                check_point(x, y)?;
                Handler::Point
            }
        };
        let target = self.view.handler(event).ok_or("no handler registered")?;
        let prefix = self.stack.len();
        match input {
            Event::Click => self.stack.push(Value::Int(1)),
            Event::Point(x, y) => self.stack.extend([Value::Int(x), Value::Int(y)]),
        }
        self.stack.push(Value::Token {
            target,
            effect: target,
        });
        let result = self.evaluate("execute", None);
        self.stack.truncate(prefix);
        result
    }

    pub fn continuing(&self) -> bool {
        !self.pending.is_empty()
    }

    /// EOF inside a definition, control block or comment requests another line.
    pub fn feed(&mut self, line: &str) -> Result<Option<String>, String> {
        self.output.clear();
        if line.trim().eq_ignore_ascii_case("reset") {
            self.pending.clear();
        }
        let mut input = std::mem::take(&mut self.pending);
        if input.len() + line.len() > MAX_INPUT {
            return Err("input exceeds 64 KiB".into());
        }
        input.push_str(line);
        match syntax::parse_with_types(&input, true, &self.named_types, &self.scopes) {
            Err(e) if e.span.start == input.len() && input.len() < MAX_INPUT => {
                input.push('\n');
                self.pending = input;
                Ok(None)
            }
            Err(e) => Err(e.render("input", &input)),
            Ok(parsed) => self.dispatch(&input, parsed).map(Some),
        }
    }

    /// Execute a complete submission, with commands recognized on their own lines.
    pub fn submit(&mut self, input: &str) -> Result<String, String> {
        self.output.clear();
        if input.len() > MAX_INPUT {
            return Err("input exceeds 64 KiB".into());
        }
        let parsed = syntax::parse_with_types(input, true, &self.named_types, &self.scopes)
            .map_err(|e| e.render("input", input))?;
        self.dispatch(input, parsed)
    }

    fn check_imports(&self, input: &str, names: &syntax::Namespaces) -> Result<(), String> {
        // Resumed imports have offset zero. Check only the new input, including
        // any declarations inside an inline module, before committing changes.
        if !self.hidden_modules.is_empty() {
            crate::packages::check_imports(&self.hidden_modules, names, 0)
                .map_err(|e| e.render("input", input))?;
        }
        Ok(())
    }

    fn dispatch(&mut self, input: &str, parsed: syntax::Input<'_>) -> Result<String, String> {
        self.check_imports(input, &parsed.names)?;
        if !parsed.goals.is_empty() {
            return self.declare_goal(input, &parsed);
        }
        if parsed.laws.len() == 1
            && parsed.definitions.is_empty()
            && parsed.tests.is_empty()
            && parsed.expression.is_empty()
            && let Some(msg) = self.attach_law(input)
        {
            return Ok(msg);
        }
        if parsed.definitions.iter().any(|d| {
            self.drafts
                .contains_key(&parsed.names.path(&d.name).to_ascii_lowercase())
        }) {
            return Err("name reserved by an open goal".into());
        }
        if parsed.end > 0 {
            return self.evaluate(input, None);
        }
        let Some((first, rest)) = parsed.expression.split_first() else {
            return Ok(self.display());
        };
        let Token::Word(command) = first.value else {
            return self.evaluate(input, None);
        };
        match command.to_ascii_lowercase().as_str() {
            "goals" if rest.is_empty() && !self.scopes.has_root("goals") => {
                let all = self
                    .drafts
                    .keys()
                    .map(|name| format!("{name} · open"))
                    .chain(
                        self.origins
                            .iter()
                            .map(|(name, origin)| format!("{name} · accepted · {origin}")),
                    )
                    .collect::<Vec<_>>();
                Ok(if all.is_empty() {
                    "No goals".into()
                } else {
                    all.join("\n")
                })
            }
            "solve" if rest.len() == 1 && !self.scopes.has_root("solve") => {
                self.goal_command(&input[rest[0].span.clone()].to_ascii_lowercase())
            }
            "help" if rest.is_empty() => Ok(HELP.into()),
            ".s" if rest.is_empty() => Ok(self.display()),
            "clear" if rest.is_empty() => {
                self.stack.clear();
                Ok(self.display())
            }
            "reset" if rest.is_empty() => {
                *self = self.fresh();
                Ok("Session reset".into())
            }
            "words" if rest.is_empty() => Ok(self
                .words()
                .map(|w| match w.kind {
                    "template" | "generated" | "compiler" | "record" | "generic" => {
                        format!("{} [{}]", w.name, w.kind)
                    }
                    _ => w.name,
                })
                .collect::<Vec<_>>()
                .join(" ")),
            "see" => {
                let [target] = rest else {
                    return Err("usage: see NAME".into());
                };
                let spelling = &input[target.span.clone()];
                let name = self
                    .scopes
                    .inspection_key(spelling)
                    .map_err(|e| e.message)?;
                if let Some(draft) = self.drafts.get(&name) {
                    return Ok(format!("open goal {name} · {} bytes", draft.size()));
                }
                if let Some(origin) = self.origins.get(&name) {
                    return Ok(format!("{name} · accepted · {origin}"));
                }
                let word = self
                    .words()
                    .find(|w| w.name.eq_ignore_ascii_case(&name))
                    .ok_or("unknown word")?;
                if word.user || word.library {
                    Ok(word.detail)
                } else {
                    Ok(format!(
                        "{} ( {} )  {}",
                        word.name, word.effect, word.detail
                    ))
                }
            }
            _ => self.evaluate(input, None),
        }
    }

    /// Step through checked kforth code against the current dictionary and stack.
    /// Terminal commands are outside the interpreter. Only success commits the submission.
    pub fn debug(
        &mut self,
        input: &str,
        client: &mut dyn crate::debug::Debugger,
    ) -> Result<String, String> {
        self.output.clear();
        if input.len() > MAX_INPUT {
            return Err("input exceeds 64 KiB".into());
        }
        let parsed = syntax::parse_with_types(input, true, &self.named_types, &self.scopes)
            .map_err(|e| e.render("input", input))?;
        self.check_imports(input, &parsed.names)?;
        self.evaluate_with(input, None, Some(client), false, false)
    }

    /// Step through a fresh editor program, including its implicit main if present.
    pub fn debug_run(
        &mut self,
        source: &str,
        client: &mut dyn crate::debug::Debugger,
    ) -> Result<String, String> {
        self.output.clear();
        if source.len() > MAX_INPUT {
            return Err("input exceeds 64 KiB".into());
        }
        let linked = crate::libraries::assemble(source, &[])?;
        let mut fresh = self.fresh();
        let result = fresh.evaluate_with(&linked, Some(&linked), Some(client), false, false)?;
        *self = fresh;
        Ok(result)
    }

    /// Load only definitions from a locked project. Start with an empty stack
    /// and leave execution of main to the person at the terminal.
    pub fn from_project(project: &crate::packages::bundle::Project) -> Result<Self, String> {
        Self::from_solutions(project, &crate::synth::Solutions::default())
    }
    pub fn from_solutions(
        project: &crate::packages::bundle::Project,
        solutions: &crate::synth::Solutions,
    ) -> Result<Self, String> {
        let source = project.assemble()?;
        if source.len() > MAX_INPUT {
            return Err("input exceeds 64 KiB".into());
        }
        let mut session = Self::default();
        if crate::synth::has_goals(&source).map_err(|e| source.render(e, "root"))? {
            let text = solutions.materialize(&source)?;
            session.evaluate_with(&text, None, None, false, true)?;
            session.origins = solutions
                .origins()
                .filter(|(name, _)| {
                    session
                        .words
                        .iter()
                        .any(|w| w.name.eq_ignore_ascii_case(name))
                })
                .map(|(k, v)| (k.into(), v))
                .collect();
        } else {
            crate::check(&source).map_err(|e| source.render(e, "root"))?;
            session.evaluate_with(&source, None, None, false, true)?;
        }
        session.hidden_modules = project.resolution().hidden.clone();
        Ok(session)
    }

    /// Replace the session only after the whole editor program succeeds.
    /// A definitions-only program with a main word runs that word once.
    pub fn run(&mut self, source: &str) -> Result<String, String> {
        self.run_with_libraries(source, &[])
    }

    /// Run a complete project as one candidate, preserving this session on failure.
    pub fn run_with_libraries(
        &mut self,
        source: &str,
        libraries: &[&str],
    ) -> Result<String, String> {
        self.output.clear();
        if source.len() + libraries.iter().map(|s| s.len() + 1).sum::<usize>() > MAX_INPUT {
            return Err("input exceeds 64 KiB".into());
        }
        let linked = crate::libraries::assemble(source, libraries)?;
        self.run_linked(&linked)
    }

    /// Run an edited caller with the original locked libraries. Do not change
    /// prompt visibility until the new dictionary and main have succeeded.
    pub fn run_locked(
        &mut self,
        resolution: &crate::packages::Resolution,
        caller: &str,
    ) -> Result<String, String> {
        self.output.clear();
        let linked = resolution.assemble(caller)?;
        let result = self.run_linked(&linked)?;
        self.hidden_modules = resolution.hidden.clone();
        Ok(result)
    }

    fn run_linked(&mut self, linked: &crate::libraries::Source<'_>) -> Result<String, String> {
        let mut fresh = self.fresh();
        let result = fresh.evaluate(linked, Some(linked))?;
        *self = fresh;
        Ok(result)
    }

    fn evaluate(
        &mut self,
        input: &str,
        project: Option<&crate::libraries::Source<'_>>,
    ) -> Result<String, String> {
        self.evaluate_with(input, project, None, false, false)
    }

    fn evaluate_with(
        &mut self,
        input: &str,
        project: Option<&crate::libraries::Source<'_>>,
        mut client: Option<&mut dyn crate::debug::Debugger>,
        implicit_main: bool,
        load_only: bool,
    ) -> Result<String, String> {
        if input.len() > MAX_INPUT {
            return Err("input exceeds 64 KiB".into());
        }
        // Retain only definitions. Rechecking their source keeps borrowed IR local
        // to this invocation and never replays an earlier stack operation.
        let prefix = self.definitions.len();
        let source = format!("{}{input}", self.definitions);
        let types: Vec<_> = self.stack.iter().map(Value::ty).collect();
        let mut captures = self.captures.clone();
        let tokens = self
            .stack
            .iter()
            .enumerate()
            .filter_map(|(slot, v)| {
                if let Value::Token { target, .. } = v {
                    Some((slot, *target))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        let checked =
            checker::check_submission(&source, &types, &mut captures, &tokens).map_err(|e| {
                if let Some(linked) = project {
                    linked.render(e, "editor")
                } else {
                    e.render_input("input", &source, prefix)
                }
            })?;
        // A submitted suite is a probe of the current session. Keep even
        // successful definitions in this submission out of the saved dictionary.
        if !load_only
            && project.is_none()
            && (checked.module.laws().iter().any(|l| l.span.start >= prefix)
                || checked
                    .module
                    .cases()
                    .iter()
                    .any(|c| c.span.start >= prefix))
        {
            if !checked.instructions.is_empty() {
                return Err("submit test declarations separately from prompt expressions".into());
            }
            let report = checked.module.test_snapshot(
                prefix,
                &self.storage,
                &self.view,
                crate::DEFAULT_SEED,
                || false,
            )?;
            let summary = report.summary();
            if report.failures.is_empty() {
                return Ok(summary);
            }
            let mut lines = report
                .failures
                .into_iter()
                .map(|e| e.render_input("input", &source, prefix))
                .collect::<Vec<_>>();
            lines.push(summary);
            return Err(lines.join("\n"));
        }
        let end = checked.end;
        if end >= MAX_INPUT {
            return Err("dictionary exceeds 64 KiB".into());
        }
        if checked.outputs.len() > STACK_LIMIT {
            return Err("stack exceeds 1024 values".into());
        }
        let mut storage = self.storage.clone();
        let mut view = self.view.clone();
        let trace = client.as_mut().map(|debugger| {
            crate::debug::Trace::new(
                &mut **debugger,
                &source,
                prefix,
                implicit_main,
                &self.stack,
                checked.module.words(),
            )
        });
        let mut failure = None;
        let (stack, output) = runtime::evaluate(
            &checked,
            &self.stack,
            &mut storage,
            &mut view,
            trace,
            &mut failure,
        )
        .map_err(|reason| match failure {
            Some(d) => {
                if let Some(p) = project {
                    p.render(d, "editor")
                } else {
                    d.render_input("input", &source, prefix)
                }
            }
            None => reason.to_string(),
        })?;
        check_pixels(&stack, 0)?;
        let reserved: usize = stack
            .iter()
            .map(|mut v| {
                while let Value::Optional(_, Some(inner)) = v {
                    v = inner;
                }
                match v {
                    Value::Map(_, map) => 1 + map.capacity * map.weight,
                    Value::Sequence(_, seq) => 1 + seq.capacity * seq.weight,
                    _ => 0,
                }
            })
            .sum();
        if reserved > runtime::storage::SEQUENCE_RETAINED {
            return Err("retained sequence capacity exceeds 16384 units".into());
        }
        storage.check_retained(runtime::leaves(&stack).filter_map(|v| match v {
            Value::Buffer(b) => Some(b),
            _ => None,
        }))?;
        if stack.iter().map(Value::text_bytes).sum::<usize>() > 1024 * 1024 {
            return Err("stack text exceeds 1 MiB".into());
        }

        let mut start = prefix;
        for (word, &stop) in checked
            .module
            .words()
            .iter()
            .zip(&checked.definition_ends)
            .skip(self.words.len())
        {
            let definition = source[start..stop].trim();
            let info = WordInfo::definition(word, definition, &source);
            if let checker::Origin::Sequence(item) = word.origin {
                self.named_types
                    .push((word.path.to_ascii_lowercase(), word.output.unwrap().ty));
                let seq = &word.path;
                let owner = word.output.unwrap().ty;
                for &(method, op) in checker::SequenceOp::methods(owner) {
                    if !op.available(item) {
                        continue;
                    }
                    let effect = WordInfo::format_effect(
                        op.inputs(owner, item).into_iter(),
                        op.output(item),
                    );
                    let name = format!("{seq}.{method}");
                    self.fields.push(WordInfo {
                        detail: format!("{name} ( {effect} )\n{definition}"),
                        name,
                        effect,
                        user: true,
                        library: false,
                        kind: info.kind,
                        declaration: None,
                    });
                }
            }
            if let checker::Origin::Enum(variants) = &word.origin {
                let output = word.output.unwrap().ty;
                self.named_types
                    .push((word.path.to_ascii_lowercase(), output));
                self.enum_labels.insert(
                    word.path.clone(),
                    variants.iter().map(|v| v.name.to_owned()).collect(),
                );
                for variant in variants {
                    let name = format!("{}.{}", word.path, variant.name);
                    let effect = WordInfo::format_effect(variant.payload.into_iter(), Some(output));
                    self.fields.push(WordInfo {
                        detail: format!("{name} ( {effect} )\n{definition}"),
                        name,
                        effect,
                        user: true,
                        library: false,
                        kind: "variant",
                        declaration: None,
                    });
                }
            }
            if let checker::Origin::Record(names) = &word.origin {
                self.named_types
                    .push((word.path.to_ascii_lowercase(), word.output.unwrap().ty));
                for (field, output) in names
                    .iter()
                    .copied()
                    .zip(word.inputs.iter().map(|v| v.ty.to_string()))
                    .chain(std::iter::once((
                        "*",
                        word.inputs
                            .iter()
                            .map(|v| v.ty.to_string())
                            .collect::<Vec<_>>()
                            .join(" "),
                    )))
                {
                    let name = format!("{}.{field}", word.path);
                    let effect = format!("{} -- {output}", word.path);
                    self.fields.push(WordInfo {
                        detail: format!("{name} ( {effect} )\n{definition}"),
                        name,
                        effect,
                        user: true,
                        library: false,
                        kind: "field",
                        declaration: None,
                    });
                }
            }
            self.words.push(info);
            start = stop;
        }
        // Only successful submissions publish concrete effects for SEE.
        for instance in checked
            .module
            .linked_words()
            .iter()
            .filter(|w| matches!(w.origin, checker::Origin::Instance))
        {
            let info = self
                .words
                .iter_mut()
                .find(|w| w.name == instance.path)
                .unwrap();
            let entry = format!("Checked ( {} )", WordInfo::effect(instance));
            if !info.detail.lines().any(|l| l == entry) {
                write!(info.detail, "\n{entry}").unwrap();
            }
        }
        self.scopes = checked.scopes;
        self.captures = captures;
        self.view = view;
        self.storage = storage;
        self.stack = stack;
        self.output = output;
        if end > prefix {
            self.definitions = source[..end].to_string();
            self.definitions.push('\n');
        }
        if checked.instructions.is_empty() {
            if project.is_some()
                && self
                    .words
                    .iter()
                    .any(|w| w.name.eq_ignore_ascii_case("main"))
            {
                return self.evaluate_with("main", None, client, true, false);
            }
            return Ok("ok".into());
        }
        Ok(self.display())
    }
}
