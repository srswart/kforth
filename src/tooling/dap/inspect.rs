//! A frame and its scopes live for exactly one stop. No cross-stop handle table.
use super::source::Program;
use crate::debug::{Frame, Snapshot, Stack};
use serde_json::{Value, json};

const SCOPE_COUNT: usize = 4;
const STRIDE: usize = SCOPE_COUNT + 1;
// At most 65 frames per stop and 100,000 instructions per launch.
const GENERATION: usize = 512;

pub(super) struct Stop<'a> {
    pub state: &'a Snapshot,
    pub number: usize,
    pub program: &'a Program,
}

fn page(args: &Value, start: &str, count: &str) -> Result<(usize, usize), String> {
    let field = |k: &str| match args.get(k) {
        None => Ok(0),
        Some(n) => n
            .as_u64()
            .and_then(|x| usize::try_from(x).ok())
            .ok_or_else(|| format!("invalid {k}")),
    };
    Ok((
        field(start)?,
        match field(count)? {
            0 => usize::MAX,
            n => n,
        },
    ))
}

fn variable(name: &str, ty: &str, value: &str) -> Value {
    json!({"name":name,"type":ty,"value":value,"variablesReference":0,
        "presentationHint":{"attributes":["readOnly"]}})
}

fn items(stack: &Stack) -> Vec<Value> {
    stack
        .items
        .iter()
        .rev()
        .enumerate()
        .map(|(n, v)| {
            variable(
                &format!("[{n}] slot {}", v.slot),
                &v.ty.to_string(),
                &v.display,
            )
        })
        .collect()
}

impl Stop<'_> {
    fn id(&self, level: usize) -> usize {
        self.number * GENERATION + STRIDE * level
    }
    fn resolve(&self, id: &Value) -> Result<(&Frame, usize), String> {
        let (frame, scope) = id
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .and_then(|n| n.checked_sub(self.id(0)))
            .and_then(|i| {
                self.state
                    .frames
                    .iter()
                    .rev()
                    .nth(i / STRIDE)
                    .map(|frame| (frame, i % STRIDE))
            })
            .ok_or("expired or unknown stop reference")?;
        Ok((frame, scope))
    }

    pub fn stack(&self, args: &Value) -> Result<Value, String> {
        let (start, count) = page(args, "startFrame", "levels")?;
        let frames: Vec<_> = self
            .state
            .frames
            .iter()
            .rev()
            .enumerate()
            .skip(start)
            .take(count)
            .map(|(level, f)| {
                let mut item = self.program.position(&f.at);
                item["id"] = json!(self.id(level));
                item["name"] = json!(f.word);
                item
            })
            .collect();
        Ok(json!({"stackFrames":frames,"totalFrames":self.state.frames.len()}))
    }

    pub fn scopes(&self, args: &Value) -> Result<Value, String> {
        let (_, scope) = self.resolve(&args["frameId"])?;
        if scope != 0 {
            return Err("expected a frame reference".into());
        }
        let id = args["frameId"].as_u64().unwrap();
        let scopes: Vec<_> = [
            "Data stack",
            "Return stack",
            "Tentative storage",
            "Execution",
        ]
        .iter()
        .enumerate()
        .map(|(n, name)| json!({"name":name,"variablesReference":id+n as u64+1,"expensive":false}))
        .collect();
        debug_assert_eq!(scopes.len(), SCOPE_COUNT);
        debug_assert!(self.state.frames.len() * STRIDE < GENERATION);
        Ok(json!({"scopes":scopes}))
    }

    pub fn variables(&self, args: &Value) -> Result<Value, String> {
        let (frame, scope) = self.resolve(&args["variablesReference"])?;
        let (start, count) = page(args, "start", "count")?;
        let entries = match scope {
            1 => items(&frame.data),
            2 => items(&frame.returns),
            3 => self
                .state
                .storage
                .iter()
                .map(|s| {
                    let display = match (s.value, s.length) {
                        (Some(n), _) => n.to_string(),
                        (_, Some(len)) => format!("{len} bytes {:?}", s.preview),
                        _ => "empty".into(),
                    };
                    variable(&s.name, s.kind, &display)
                })
                .collect(),
            4 => {
                let mut rows = vec![
                    variable("Pending output", "text", &self.state.output),
                    variable(
                        "Remaining instructions",
                        "count",
                        &self.state.remaining.to_string(),
                    ),
                    variable("Data depth", "count", &frame.data.total.to_string()),
                    variable("Return depth", "count", &frame.returns.total.to_string()),
                    variable(
                        "Declarations",
                        "count",
                        &self.state.storage_total.to_string(),
                    ),
                ];
                if let Some(g) = &frame.generated {
                    for (name, loc) in [
                        ("Invocation", &g.invocation),
                        ("Template", &g.definition),
                        ("Argument", &g.argument),
                    ] {
                        let origin = self.program.position(loc);
                        rows.push(variable(
                            name,
                            "source",
                            &format!(
                                "{} ({}:{}:{})",
                                loc.token,
                                origin["source"]["name"].as_str().unwrap_or("?"),
                                origin["line"],
                                origin["column"]
                            ),
                        ));
                    }
                }
                rows
            }
            _ => return Err("expected a scope reference".into()),
        };
        let vars = entries
            .into_iter()
            .skip(start)
            .take(count)
            .collect::<Vec<_>>();
        Ok(json!({"variables":vars}))
    }
}
