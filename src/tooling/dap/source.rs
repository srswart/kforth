//! One explicit launch pins the exact source bytes, attachment order and stop sites.
use super::super::{Encoding, Position};
use crate::{
    checker::{self, Origin},
    debug::{File, Location},
    libraries,
    repl::MAX_INPUT,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

const STANDARD: &str = include_str!("../../checker/standard.kf");

#[derive(Clone, Copy)]
pub(super) struct Bases {
    pub line: usize,
    pub column: usize,
}

impl Bases {
    pub fn new(options: &Value) -> Result<Self, String> {
        if options.get("pathFormat").is_some_and(|v| v != "path") {
            return Err("kforth requires local source paths".into());
        }
        Ok(Self {
            line: usize::from(options["linesStartAt1"] != false),
            column: usize::from(options["columnsStartAt1"] != false),
        })
    }
}

struct Document {
    path: PathBuf,
    text: String,
    start: usize,
}

fn read(path: &Path) -> Result<String, String> {
    if !path.is_file() {
        return Err(format!(
            "expected a regular kforth source file at {}",
            path.display()
        ));
    }
    let file = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err("expected a regular kforth source file".into());
    }
    let mut text = String::new();
    file.take(MAX_INPUT as u64 + 1)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    if text.len() > MAX_INPUT {
        return Err("source exceeds 64 KiB".into());
    }
    Ok(text)
}

pub(super) struct Program {
    pub text: String,
    pub stop_on_entry: bool,
    bases: Bases,
    cwd: PathBuf,
    files: Vec<Document>,
    sites: BTreeSet<usize>,
    active: BTreeSet<usize>,
}

impl Program {
    pub fn load(args: &Value, bases: Bases) -> Result<Self, String> {
        let unsupported = "launch supports the checked kforth interpreter only, not native or compiled Wasm targets";
        for key in ["target", "backend", "mode"] {
            if args.get(key).is_some_and(|v| v != "interpreter") {
                return Err(unsupported.into());
            }
        }
        if args["noDebug"] == true {
            return Err("noDebug is unsupported".into());
        }
        let root = args["program"]
            .as_str()
            .ok_or("launch requires a program path")?;
        let cwd =
            std::path::absolute(args["cwd"].as_str().unwrap_or(".")).map_err(|e| e.to_string())?;
        let mut files = vec![];
        let libs = match args.get("libraries") {
            None => &[][..],
            Some(Value::Array(paths)) if paths.len() <= 64 => paths.as_slice(),
            _ => return Err("expected up to 64 explicit library paths".into()),
        };
        let mut total = libs.len();
        for name in std::iter::once(Some(root)).chain(libs.iter().map(Value::as_str)) {
            let path = cwd.join(name.ok_or("invalid library path")?);
            if path.extension().is_none_or(|ext| ext != "kf") {
                return Err(unsupported.into());
            }
            if files.iter().any(|f: &Document| f.path == path) {
                return Err("duplicate source".into());
            }
            let text = read(&path)?;
            total += text.len();
            if total > MAX_INPUT {
                return Err("linked source exceeds 64 KiB".into());
            }
            files.push(Document {
                path,
                text,
                start: 0,
            });
        }
        let libraries: Vec<_> = files[1..].iter().map(|f| f.text.as_str()).collect();
        let project =
            libraries::assemble_project(&files[0].text, &libraries).map_err(|e| e.message)?;
        let text = project.source.to_string();
        let layout = project.layout();
        // Check only. Neither the launch nor setting a breakpoint runs the entry point.
        let submission = checker::check_submission(&text, &[], &mut Default::default(), &[])
            .map_err(|e| project.source.render(e, root))?;
        if submission.instructions.is_empty() {
            let main = submission
                .module
                .words()
                .iter()
                .find(|w| w.path.eq_ignore_ascii_case("main"))
                .ok_or("expected an expression or a main word")?;
            if !main.emitted() || !main.inputs.is_empty() {
                return Err("main must be executable without arguments".into());
            }
        }
        let sites = submission
            .module
            .linked_words()
            .iter()
            .filter(|w| w.emitted() && !matches!(w.origin, Origin::Library))
            .flat_map(|w| w.instructions.iter())
            .chain(&submission.instructions)
            .map(|i| i.span.start)
            .collect();
        for (start, index) in layout {
            files[index].start = start;
        }
        files.sort_by_key(|file| file.start);
        Ok(Self {
            text,
            bases,
            cwd,
            files,
            sites,
            active: BTreeSet::new(),
            stop_on_entry: args["stopOnEntry"] == true,
        })
    }

    pub fn unchanged(&self) -> Result<(), String> {
        for file in &self.files {
            if read(&file.path).as_deref() != Ok(file.text.as_str()) {
                return Err(format!(
                    "Source changed since launch. Restart to load {}",
                    file.path.display()
                ));
            }
        }
        Ok(())
    }

    fn document(&self, source: &Value) -> Option<&Document> {
        let path = self.cwd.join(source["path"].as_str()?);
        self.files.iter().find(|f| f.path == path)
    }

    pub fn content(&self, args: &Value) -> Result<Value, String> {
        let text = match args["sourceReference"].as_u64().unwrap_or_default() {
            1 => STANDARD,
            0 => self
                .document(&args["source"])
                .ok_or("unknown launch source")?
                .text
                .as_str(),
            _ => return Err("unknown source reference".into()),
        };
        Ok(json!({"content":text,"mimeType":"text/plain"}))
    }

    pub fn position(&self, at: &Location) -> Value {
        let (source, text, start) = if at.file == File::Standard {
            (
                json!({"name":"standard.kf","sourceReference":1}),
                STANDARD,
                0,
            )
        } else {
            let i = self.files.partition_point(|f| f.start <= at.span.start);
            let file = &self.files[i - 1];
            (
                json!({"name":file.path.file_name().and_then(|n|n.to_str()),"path":file.path}),
                file.text.as_str(),
                file.start,
            )
        };
        let pos = Encoding::Utf16
            .position(text, at.span.start - start)
            .expect("checked source boundary");
        json!({"source":source,"line":pos.line+self.bases.line,"column":pos.character+self.bases.column})
    }

    pub fn hit(&self, at: &Location) -> Option<usize> {
        (at.file == File::Input && self.active.contains(&at.span.start))
            .then_some(at.span.start + 1)
    }

    pub fn replace(&mut self, args: &Value) -> Result<Value, String> {
        // An omitted list clears this source. Older clients may send only lines.
        let legacy;
        let points: &[Value] = match (args.get("breakpoints"), args.get("lines")) {
            (None, None) => &[],
            (Some(Value::Array(points)), _) if points.len() <= 512 => points,
            (None, Some(Value::Array(lines))) if lines.len() <= 512 => {
                legacy = lines
                    .iter()
                    .map(|line| json!({"line":line}))
                    .collect::<Vec<_>>();
                &legacy
            }
            _ => return Err("expected up to 512 breakpoints".into()),
        };
        let file = self.document(&args["source"]);
        let mut next = vec![];
        let changed = args["sourceModified"] == true || self.unchanged().is_err();
        let mut replies = vec![];
        for point in points {
            let resolved = if changed {
                Err("source changed since launch")
            } else if point.get("condition").is_some()
                || point.get("logMessage").is_some()
                || point.get("hitCondition").is_some()
            {
                Err("only unconditional breakpoints are supported")
            } else if let Some(doc) = file {
                self.resolve(doc, point)
                    .ok_or("no checked instruction at this position")
            } else {
                Err("source is outside this launch")
            };
            match resolved {
                Ok((offset, column)) => {
                    next.push(offset);
                    replies.push(
                        json!({"verified":true,"id":offset+1,"line":point["line"],"column":column}),
                    );
                }
                Err(message) => replies.push(json!({"verified":false,"message":message})),
            }
        }
        if let Some(doc) = file {
            let span = doc.start..doc.start + doc.text.len();
            self.active.retain(|offset| !span.contains(offset));
            self.active.extend(next);
        }
        Ok(json!({"breakpoints":replies}))
    }

    fn resolve(&self, doc: &Document, point: &Value) -> Option<(usize, usize)> {
        let line = usize::try_from(point["line"].as_u64()?)
            .ok()?
            .checked_sub(self.bases.line)?;
        let character = match point.get("column") {
            None => 0,
            Some(v) => usize::try_from(v.as_u64()?)
                .ok()?
                .checked_sub(self.bases.column)?,
        };
        let byte = Encoding::Utf16.offset(&doc.text, Position { line, character })?;
        let &site = self
            .sites
            .range(doc.start + byte..doc.start + doc.text.len())
            .next()?;
        let pos = Encoding::Utf16.position(&doc.text, site - doc.start)?;
        (pos.line == line).then_some((site, pos.character + self.bases.column))
    }
}
