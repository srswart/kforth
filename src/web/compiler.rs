//! One-shot compiler requests. This adapter never borrows the interpreter session.
use kforth::{
    backend::emit_wasm,
    libraries::{Site, assemble_project},
    repl::MAX_INPUT,
    synth::{self, Solutions},
};
use serde_json::{Value, json};
use std::cell::RefCell;

const MAX_REQUEST: usize = 6 * MAX_INPUT + 16; // JSON can escape one byte as \u00xx.
const MAX_ARTIFACT: usize = 1 << 20;
const MAX_METADATA: usize = 512 << 10;
const MAX_MESSAGE: usize = 4096;

#[derive(Default)]
struct Compiler {
    input: Option<Vec<u8>>,
    metadata: Vec<u8>,
    artifact: Vec<u8>,
}

thread_local! {
    static COMPILER: RefCell<Compiler> = RefCell::default();
}

fn location(site: Site) -> Value {
    json!({
        "source": site.file, "line": site.line, "column": site.column,
        "start": site.span.start, "end": site.span.end
    })
}

fn diagnostic(stage: &str, message: &str, site: Option<Site>) -> Value {
    let end = message.floor_char_boundary(MAX_MESSAGE);
    json!({
        "stage": stage, "message": &message[..end], "truncated": end < message.len(),
        "location": site.map(location)
    })
}

fn compile(
    input: &[u8],
    seed: Option<u64>,
    action: Option<u64>,
) -> Result<(Value, Vec<u8>), Value> {
    let (root, libs, saved) =
        serde_json::from_slice::<(String, Vec<String>, Option<String>)>(input)
            .or_else(|_| {
                serde_json::from_slice::<(String, Vec<String>)>(input).map(|(s, v)| (s, v, None))
            })
            .map_err(|_| diagnostic("input", "Expected root and library source strings", None))?;
    if saved.as_ref().is_some_and(|s| s.len() > 65536) {
        return Err(diagnostic("input", "Solution lock exceeds 64 KiB", None));
    }
    if root.len() + libs.iter().map(|s| s.len() + 1).sum::<usize>() > MAX_INPUT {
        return Err(too_large());
    }
    let files = libs.iter().map(String::as_str).collect::<Vec<_>>();
    let project = assemble_project(&root, &files)
        .map_err(|e| diagnostic("link", &e.message, Some(e.site)))?;
    if let Some(time) = action {
        let fail = |message: String| diagnostic("solve", &message, None);
        let input = &project.source;
        let offset = input.len() - root.len();
        if synth::has_goals(&input[..offset]).map_err(|e| fail(e.message))?
            || !synth::has_goals(&root).unwrap_or(true)
        {
            return Err(fail("Place goals in the editor root".into()));
        }
        let (lock, report) = if let Some(lock) = saved {
            let solutions = Solutions::open(input, Some(&lock)).map_err(|e| fail(e.message))?;
            let origins = solutions
                .origins()
                .map(|(n, s)| format!("{n} · {s}"))
                .collect::<Vec<_>>()
                .join("\n");
            (lock, origins)
        } else {
            let update = synth::solve(input, None, None, None, time, || false).map_err(fail)?;
            (update.lock, update.report)
        };
        if lock.len() > 65536 {
            return Err(fail("Solution lock exceeds 64 KiB".into()));
        }
        let resolved = Solutions::open(input, Some(&lock))
            .map_err(|e| fail(e.message))?
            .materialize(input)
            .map_err(fail)?;
        return Ok((
            json!({"error":false,"lock":lock,"report":report,"resolved":&resolved[offset..]}),
            vec![],
        ));
    }
    let solutions = Solutions::open(&project.source, saved.as_deref())
        .map_err(|e| diagnostic("check", &e.message, Some(project.locate(&e.span))))?;
    let module = solutions.verify(&project.source).map_err(|e| {
        let mut error = diagnostic("check", &e.message, Some(project.locate(&e.span)));
        if let Some(span) = e.borrow_span {
            error["borrow"] = location(project.locate(&span));
        }
        if let Some(span) = e.expansion_span {
            error["expansion"] = location(project.locate(&span));
        }
        error
    })?;
    if let Some(seed) = seed {
        if !module.has_tests() {
            return Err(diagnostic("test", "No tests or laws found", None));
        }
        let report = module
            .run_tests_seeded(seed)
            .map_err(|e| diagnostic("test", &e, None))?;
        let summary = report.summary();
        let failures = report
            .failures
            .into_iter()
            .map(|e| {
                let mut item = diagnostic("test", &e.message, Some(project.locate(&e.span)));
                if let Some(call) = e.call_span {
                    item["call"] = location(project.locate(&call));
                }
                item
            })
            .collect::<Vec<_>>();
        return Ok((
            json!({"error":false,"summary":summary,"failures":failures}),
            Vec::new(),
        ));
    }
    let bytes = emit_wasm(&module).map_err(|message| diagnostic("emit", &message, None))?;
    if bytes.len() > MAX_ARTIFACT {
        return Err(diagnostic("limit", "Module exceeds 1 MiB", None));
    }

    // Describe checked kforth signatures, excluding hidden parameters and ABI helpers.
    let exports = module
        .words()
        .iter()
        .filter(|word| word.exported)
        .map(|word| {
            json!({
                "name": word.name,
                "inputs": word.inputs.iter().map(|v| v.ty.to_string()).collect::<Vec<_>>(),
                "output": word.output.map(|v| v.ty.to_string())
            })
        })
        .collect::<Vec<_>>();
    let mut sources = vec!["editor"];
    sources.extend(project.modules);
    Ok((
        json!({"error": false, "exports": exports, "sources": sources}),
        bytes,
    ))
}

fn too_large() -> Value {
    diagnostic("input", "Project source exceeds 64 KiB", None)
}

#[unsafe(no_mangle)]
pub extern "C" fn prepare_compile(size: usize) -> *mut u8 {
    COMPILER.with_borrow_mut(|state| {
        // Even a refused allocation invalidates both halves of the last result.
        *state = Compiler::default();
        if size > MAX_REQUEST {
            return std::ptr::null_mut();
        }
        state.input.insert(vec![0; size]).as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn compile_project() -> *const u8 {
    reply(None, None)
}

#[unsafe(no_mangle)]
pub extern "C" fn test_project(seed: u64) -> *const u8 {
    reply(Some(seed), None)
}

#[unsafe(no_mangle)]
pub extern "C" fn solve_project(seconds: u64) -> *const u8 {
    reply(None, Some(seconds))
}

fn reply(seed: Option<u64>, action: Option<u64>) -> *const u8 {
    COMPILER.with_borrow_mut(|state| {
        state.artifact.clear();
        let result = state
            .input
            .take()
            .ok_or_else(too_large)
            .and_then(|input| compile(&input, seed, action));
        let error = match result {
            Ok((reply, bytes)) => {
                let metadata = serde_json::to_vec(&reply).unwrap();
                if metadata.len() <= MAX_METADATA {
                    state.metadata = metadata;
                    state.artifact = bytes;
                    return state.metadata.as_ptr();
                }
                diagnostic("limit", "Module metadata exceeds 512 KiB", None)
            }
            Err(error) => error,
        };
        state.metadata = serde_json::to_vec(&json!({"error": true, "diagnostic": error})).unwrap();
        state.metadata.as_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn compile_reply_size() -> usize {
    COMPILER.with_borrow(|state| state.metadata.len())
}

#[unsafe(no_mangle)]
pub extern "C" fn artifact_ptr() -> *const u8 {
    COMPILER.with_borrow(|state| {
        if state.artifact.is_empty() {
            std::ptr::null()
        } else {
            state.artifact.as_ptr()
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn artifact_size() -> usize {
    COMPILER.with_borrow(|state| state.artifact.len())
}
