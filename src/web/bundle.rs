//! A browser project is separate from the running console. Only Run can
//! install definitions into that session. Neither inspection nor export can.
use super::{ENGINE, MAX_INPUT, Session};
use kforth::packages::bundle::{self, Project};
use serde_json::{Value, json};
use std::cell::RefCell;

thread_local! {
    static UPLOAD: RefCell<Option<(usize, Vec<u8>)>> = const { RefCell::new(None) };
    static CURRENT: RefCell<Option<Project>> = const { RefCell::new(None) };
}

// Use raw bytes. Text decoding in the browser could strip a BOM or normalize
// newlines before the entry hashes and the trusted lock have been checked.
#[unsafe(no_mangle)]
pub extern "C" fn prepare_bundle(lock: usize, archive: usize) -> *mut u8 {
    UPLOAD.with_borrow_mut(|slot| {
        *slot = None;
        if lock > 4 << 20 || archive > bundle::MAX_BYTES {
            return std::ptr::null_mut();
        }
        let (_, data) = slot.insert((lock, vec![0; lock + archive]));
        data.as_mut_ptr()
    })
}

fn check_size(project: &Project, caller: &str) -> Result<(), String> {
    let size = project
        .resolution()
        .packages()
        .iter()
        .flat_map(|p| &p.sources)
        .map(|s| s.len() + 1)
        .sum::<usize>();
    if size + caller.len() > MAX_INPUT {
        return Err("Project source exceeds 64 KiB".into());
    }
    Ok(())
}

fn open() -> Result<Value, String> {
    let (split, data) = UPLOAD.take().ok_or("Missing or oversized bundle upload")?;
    let (lock, archive) = data.split_at(split);
    let expected = str::from_utf8(lock).map_err(|_| "Expected a UTF-8 lock")?;
    let project = bundle::import(archive, expected)?;
    check_size(&project, project.caller())?;
    let source = project.assemble()?;
    kforth::check(&source).map_err(|e| source.render(e, "main.kf"))?;
    let mut files = Vec::new();
    let mut packages = Vec::new();
    for p in project.resolution().packages() {
        let m = &p.manifest;
        let mut modules = Vec::new();
        for (module, text) in m.modules.iter().zip(&p.sources) {
            modules.push(&module.name);
            files.push(json!([format!("{}/{}", m.name, module.path), text]));
        }
        packages.push(json!({"name": m.name, "version": m.version, "modules": modules}));
    }
    let info = json!({"root": project.caller(), "files": files, "packages": packages});
    CURRENT.set(Some(project));
    Ok(info)
}

fn response(result: Result<Value, String>) -> *const u8 {
    ENGINE.with_borrow_mut(|engine| {
        engine.json(&result.unwrap_or_else(|error| json!({"error": error})))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn open_bundle() -> *const u8 {
    response(open())
}

#[unsafe(no_mangle)]
pub extern "C" fn close_bundle() {
    CURRENT.set(None);
}

fn selected<T>(f: impl FnOnce(&Project) -> Result<T, String>) -> Result<T, String> {
    CURRENT.with_borrow(|slot| f(slot.as_ref().ok_or("Open a verified bundle first")?))
}

pub(super) fn run(session: &mut Session, caller: &str) -> Result<String, String> {
    selected(|p| {
        check_size(p, caller)?;
        session.run_locked(p.resolution(), caller)
    })
}

// The compiler runs in a fresh worker. Before sending the identical texts,
// check the edited caller's imports against the selected direct packages.
#[unsafe(no_mangle)]
pub extern "C" fn check_bundle(save: bool) -> *const u8 {
    let result = selected(|p| {
        ENGINE.with_borrow_mut(|engine| {
            let caller = str::from_utf8(&engine.input).map_err(|_| "Expected UTF-8 source")?;
            check_size(p, caller)?;
            let source = p.resolution().assemble(caller)?;
            if !save {
                return Ok(json!({}));
            }
            kforth::check(&source).map_err(|e| source.render(e, "main.kf"))?;
            engine.input = bundle::export(p.resolution(), caller)?;
            Ok(json!({"ptr":engine.input.as_ptr() as usize,"size":engine.input.len()}))
        })
    });
    response(result)
}
