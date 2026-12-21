//! An editor owns the open buffers. Source URIs are opaque identities, never paths to open.
use super::super::{Diagnostic, Encoding, Location, Position, Snapshot, Workspace};
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Files = BTreeMap<String, Vec<String>>;

pub(super) struct Documents {
    pub workspace: Workspace,
    pub pull: bool,
    related: bool,
    full: bool,
    libraries: Files,
    // A failed incremental edit invalidates the base for subsequent ranges.
    waiting: BTreeMap<String, i32>,
    published: BTreeMap<String, Value>,
}

pub(super) enum Update {
    Changed,
    Closed(String, i32),
    NeedFull(String, i32),
}

fn position(v: &Value) -> Option<Position> {
    Some(Position {
        line: v["line"].as_u64()?.try_into().ok()?,
        character: v["character"].as_u64()?.try_into().ok()?,
    })
}

fn edit(text: &str, encoding: Encoding, changes: &Value, full: bool) -> Option<String> {
    let changes = changes.as_array()?;
    let mut text = text.to_owned();
    for change in changes {
        let replacement = change["text"].as_str()?;
        if let Some(range) = change.get("range") {
            if full {
                return None;
            }
            let start = encoding.offset(&text, position(&range["start"])?)?;
            let end = encoding.offset(&text, position(&range["end"])?)?;
            if start > end {
                return None;
            }
            text.replace_range(start..end, replacement);
        } else {
            text = replacement.to_owned();
        }
    }
    (!changes.is_empty()).then_some(text)
}

impl Documents {
    pub fn initialize(params: &Value) -> Option<(Self, Value)> {
        let caps = &params["capabilities"];
        let options = &params["initializationOptions"];
        if !caps.is_object() || !(options.is_null() || options.is_object()) {
            return None;
        }
        let (name, encoding) = caps["general"]["positionEncodings"]
            .as_array()
            .into_iter()
            .flatten()
            .find_map(|s| match s.as_str()? {
                "utf-8" => Some(("utf-8", Encoding::Utf8)),
                "utf-16" => Some(("utf-16", Encoding::Utf16)),
                "utf-32" => Some(("utf-32", Encoding::Utf32)),
                _ => None,
            })
            .unwrap_or(("utf-16", Encoding::Utf16));
        let full = options["fullSync"] == true;
        let pull = options["pullDiagnostics"] == true;
        // The relatedInformation capability belongs to publishDiagnostics.
        let related =
            pull || caps["textDocument"]["publishDiagnostics"]["relatedInformation"] == true;
        let mut workspace = Workspace::new(encoding);
        let libraries: Files = serde_json::from_value(
            options
                .get("libraries")
                .cloned()
                .unwrap_or_else(|| json!({})),
        )
        .ok()?;
        let sources: BTreeMap<String, String> =
            serde_json::from_value(options.get("sources").cloned().unwrap_or_else(|| json!({})))
                .ok()?;
        for (uri, text) in sources {
            workspace.set_disk(&uri, &text);
        }
        let mut offered = json!({
            "positionEncoding":name,
            "hoverProvider":true, "codeActionProvider":true,
            "executeCommandProvider":{"commands":["kforth.test"]},
            "definitionProvider":true,
            "completionProvider":{"triggerCharacters":[":","."]},
            "textDocumentSync":{"openClose":true, "change":if full {1} else {2}}
        });
        if pull {
            offered["diagnosticProvider"] =
                json!({"interFileDependencies":true,"workspaceDiagnostics":false});
        }
        let docs = Self {
            workspace,
            pull,
            full,
            related,
            libraries,
            waiting: BTreeMap::new(),
            published: BTreeMap::new(),
        };
        Some((
            docs,
            json!({"capabilities":offered,
            "serverInfo":{"name":"kforth","version":env!("CARGO_PKG_VERSION")}}),
        ))
    }

    pub fn version(&self, uri: &str) -> Option<i32> {
        self.workspace.0.documents.get(uri)?.version()
    }

    pub fn query(&self, method: &str, uri: &str, params: &Value) -> Option<Query> {
        self.version(uri)?;
        if method == "textDocument/diagnostic" {
            return Some(Query::Diagnostic);
        }
        if self.waiting.contains_key(uri) {
            return None;
        }
        let at = position(&params["position"])?;
        self.workspace
            .0
            .encoding
            .offset(self.workspace.snapshot().text(uri)?, at)?;
        match method {
            "textDocument/hover" => Some(Query::Hover(at)),
            "textDocument/definition" => Some(Query::Definition(at)),
            "textDocument/completion" => Some(Query::Completion(at)),
            _ => None,
        }
    }

    pub fn update(&mut self, method: &str, params: &Value) -> Option<Update> {
        let doc = &params["textDocument"];
        let uri = doc["uri"].as_str().filter(|s| !s.is_empty())?;
        let current = self.version(uri);
        if method == "textDocument/didClose" {
            let version = self.waiting.remove(uri).or(current)?;
            self.workspace.close(uri);
            self.workspace.remove_root(uri);
            self.published.remove(uri);
            self.refresh_roots();
            return Some(Update::Closed(uri.into(), version));
        }
        let version = i32::try_from(doc["version"].as_i64()?).ok()?;
        match method {
            "textDocument/didOpen" if current.is_none() => {
                self.workspace.edit(uri, version, doc["text"].as_str()?);
                self.refresh_roots();
            }
            "textDocument/didChange" => {
                let waiting = self.waiting.get(uri);
                if version <= waiting.copied().unwrap_or(current?) {
                    return None;
                }
                let changes = &params["contentChanges"];
                if waiting.is_some() && changes[0].get("range").is_some() {
                    self.waiting.insert(uri.into(), version);
                    return None;
                }
                let state = &self.workspace.0;
                let text = state.documents.get(uri)?.text()?;
                let Some(next) = edit(text, state.encoding, changes, self.full) else {
                    self.waiting.insert(uri.into(), version);
                    self.refresh_roots();
                    return Some(Update::NeedFull(uri.into(), version));
                };
                self.workspace.edit(uri, version, &next);
                if self.waiting.remove(uri).is_some() {
                    self.refresh_roots();
                }
            }
            _ => return None,
        }
        Some(Update::Changed)
    }

    // Check each library in its caller's graph. Checking a transitive library
    // separately without the other attachments could invent a missing import.
    fn refresh_roots(&mut self) {
        let open: Vec<_> = self
            .workspace
            .0
            .documents
            .iter()
            .filter(|(_, d)| d.version().is_some())
            .map(|(id, _)| id.clone())
            .collect();
        for uri in open {
            let files = self.libraries.get(&uri);
            let as_library = files.is_none()
                && self
                    .libraries
                    .iter()
                    .any(|(caller, deps)| self.version(caller).is_some() && deps.contains(&uri));
            let deps = files.map(Vec::as_slice).unwrap_or_default();
            let lock = super::super::solution_id(&uri);
            let eligible = uri != lock
                && !self.waiting.contains_key(&lock)
                && !as_library
                && !self.waiting.contains_key(&uri)
                && !deps.iter().any(|id| self.waiting.contains_key(id));
            let active = self.workspace.0.roots.contains_key(&uri);
            if eligible && !active {
                let files: Vec<_> = deps.iter().map(String::as_str).collect();
                self.workspace.set_root(&uri, &files);
            } else if !eligible && active {
                self.workspace.remove_root(&uri);
            }
        }
    }

    pub fn collect(&self, errors: Vec<Diagnostic>) -> BTreeMap<String, Vec<Value>> {
        let mut groups: BTreeMap<String, Vec<Value>> = self
            .workspace
            .0
            .documents
            .iter()
            .filter(|(id, d)| d.version().is_some() && !self.waiting.contains_key(*id))
            .map(|(id, _)| (id.clone(), vec![]))
            .collect();
        for error in errors {
            let primary = &error.primary;
            let open = groups.contains_key(&primary.file);
            let uri = if open { &primary.file } else { &error.root };
            let Some(items) = groups.get_mut(uri) else {
                continue;
            };
            let mut issue = json!({"severity":1, "source":"kforth", "message":error.message,
                "range":range(&primary.range.start,&primary.range.end)});
            let mut related = Vec::new();
            let mut note = |site: &Location, label: &str| {
                related.push(json!({"message":label,"location":{"uri":site.file,
                    "range":range(&site.range.start,&site.range.end)}}));
            };
            if !open {
                // Report a closed dependency at its caller, never repopulate a closed file.
                issue["message"] = json!(format!("{}: {}", primary.file, error.message));
                let zero = Position {
                    line: 0,
                    character: 0,
                };
                issue["range"] = range(&zero, &zero);
                note(primary, "library error");
            }
            if let Some(site) = error.call {
                note(&site, "called here");
            }
            if let Some(site) = error.borrow {
                note(&site, "borrow starts here");
            }
            if let Some(site) = error.expansion {
                note(&site, "while generating this word");
            }
            if self.related && !related.is_empty() {
                issue["relatedInformation"] = Value::Array(related);
            }
            if !items.contains(&issue) {
                items.push(issue);
            }
        }
        groups
    }

    pub fn publish(&mut self, uri: &str, version: i32, items: Vec<Value>, out: &mut Vec<Value>) {
        let msg = json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics",
            "params":{"uri":uri,"version":version,"diagnostics":items}});
        if self.version(uri).is_some() {
            if self.published.get(uri) == Some(&msg) {
                return;
            }
            self.published.insert(uri.into(), msg.clone());
        }
        out.push(msg);
    }
}

fn range(start: &Position, end: &Position) -> Value {
    let pos = |p: &Position| json!({"line":p.line,"character":p.character});
    json!({"start":pos(start),"end":pos(end)})
}

pub(super) enum Query {
    Diagnostic,
    Hover(Position),
    Definition(Position),
    Completion(Position),
}

impl Query {
    pub fn reply(self, snapshot: &Snapshot, uri: &str, items: &[Value]) -> Value {
        match self {
            Self::Diagnostic => json!({"kind":"full","items":items}),
            Self::Hover(at) => snapshot.hover(uri, at).map_or(Value::Null, |hover| {
                let span = hover.location.range;
                json!({"contents":{"kind":"plaintext","value":hover.description},
                    "range":range(&span.start, &span.end)})
            }),
            Self::Definition(at) => {
                let mut sites: Vec<_> = snapshot.definitions(uri, at).into_iter()
                    .map(|loc| json!({"uri":loc.file, "range":range(&loc.range.start, &loc.range.end)}))
                    .collect();
                if sites.len() <= 1 { sites.pop().unwrap_or(Value::Null) } else { Value::Array(sites) }
            }
            Self::Completion(at) => Value::Array(snapshot.completions(uri, at).into_iter()
                .map(|item| json!({"kind":3,"label":item.label,"detail":item.detail,
                    "textEdit":{"range":range(&item.replace.start, &item.replace.end),"newText":item.label}}))
                .collect()),
        }
    }
}
