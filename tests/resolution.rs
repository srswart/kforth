use kforth::{
    libraries::assemble,
    packages::{LockMode::*, lock, resolve},
    repl::Session,
};
use std::{fs, path::PathBuf};

const ROOTS: &[&str] = &["scale-double", "scale-triple"];
const COMBINED: &str = include_str!("../examples/library/combined.kf");
const DIFFERENCE: &str = include_str!("../examples/library/difference.kf");

struct Project(PathBuf);

impl Project {
    fn new(label: &str) -> Self {
        let p = Self(std::env::temp_dir().join(format!(
            "kforth-{label}-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap()
        )));
        fs::create_dir(&p.0).unwrap();
        for file in ["base", "double", "triple"] {
            for ext in ["kf", "kfp"] {
                let name = format!("{file}.{ext}");
                fs::copy(format!("examples/library/{name}"), p.0.join(name)).unwrap();
            }
        }
        p
    }
    fn candidates(&self) -> Vec<PathBuf> {
        fs::read_dir(&self.0)
            .unwrap()
            .map(|f| f.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "kfp"))
            .collect()
    }
    fn edit(&self, file: &str, from: &str, to: &str) {
        let path = self.0.join(file);
        let old = fs::read_to_string(&path).unwrap();
        assert!(old.contains(from));
        fs::write(path, old.replace(from, to)).unwrap();
    }
    fn version(&self, file: &str, v: &str) {
        let dest = self.0.join(format!("{file}-{v}.kfp"));
        let source = fs::read_to_string(self.0.join(format!("{file}.kfp"))).unwrap();
        fs::write(
            dest,
            source.replace("version 1.0.0", &format!("version {v}")),
        )
        .unwrap();
    }
    fn path(&self) -> PathBuf {
        self.0.join("kforth.lock")
    }
    fn saved(&self) -> String {
        fs::read_to_string(self.path()).unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}

#[test]
fn diamond_is_portable_in_both_orders_and_transitive_names_stay_hidden() {
    let first = Project::new("a");
    let second = Project::new("b");
    let mut candidates = first.candidates();
    candidates.sort();
    let a = lock(&first.path(), Create, ROOTS, &candidates).unwrap();
    let reversed: Vec<_> = candidates
        .iter()
        .rev()
        .map(|p| second.0.join(p.file_name().unwrap()))
        .collect();
    let b = lock(
        &second.path(),
        Create,
        &["scale-triple", "scale-double"],
        &reversed,
    )
    .unwrap();
    assert_eq!(first.saved(), second.saved());
    assert_eq!(a.lock_text(), first.saved());
    assert_eq!(a.packages().len(), 3);
    assert_eq!(a.lock_text().matches("package scale-base ").count(), 1);
    assert!(!a.lock_text().contains(first.0.to_str().unwrap()));
    for (caller, want) in [(COMBINED, "[ 20 ]"), (DIFFERENCE, "[ 4 ]")] {
        let source = a.assemble(caller).unwrap();
        assert_eq!(source, b.assemble(caller).unwrap());
        assert_eq!(
            source,
            assemble(
                caller,
                &[
                    include_str!("../examples/library/base.kf"),
                    include_str!("../examples/library/triple.kf"),
                    include_str!("../examples/library/double.kf")
                ]
            )
            .unwrap()
        );
        assert_eq!(
            Session::default().run_with_libraries(&source, &[]).unwrap(),
            want
        );
    }
    for caller in ["use: bAsE", "module: Sneak use: Base ;module"] {
        assert!(
            a.assemble(caller).unwrap_err().contains("direct"),
            "{caller}"
        );
    }
    a.assemble("use: Double \\ use: Base\n: msg ( -- String ) \"use: Base\" string ;")
        .unwrap();
    resolve(&["scale-base"], &candidates)
        .unwrap()
        .assemble("use: Base")
        .unwrap();
}

#[test]
fn newer_versions_do_not_move_a_pin_until_an_explicit_update() {
    let p = Project::new("updates");
    for name in ["double.kfp", "triple.kfp"] {
        p.edit(name, "scale-base 1", "scale-base ^1");
    }
    p.version("base", "1.2.0");
    p.version("base", "2.0.0");
    let create = lock(&p.path(), Create, ROOTS, &p.candidates()).unwrap();
    assert!(create.lock_text().contains("package scale-base 1.2.0 "));
    let before = p.saved();
    p.version("base", "1.10.0");
    assert!(lock(&p.path(), Create, ROOTS, &p.candidates()).is_err());
    assert_eq!(
        lock(&p.path(), Locked, ROOTS, &p.candidates())
            .unwrap()
            .lock_text(),
        before
    );
    assert_eq!(p.saved(), before);
    lock(&p.path(), Update, ROOTS, &p.candidates()).unwrap();
    assert!(p.saved().contains("package scale-base 1.10.0 "));
    fs::remove_file(p.0.join("base-1.10.0.kfp")).unwrap();
    assert!(lock(&p.path(), Locked, ROOTS, &p.candidates()).is_err());
    assert!(p.saved().contains("package scale-base 1.10.0 "));
}

#[test]
fn conflicts_show_both_paths_and_cycles_do_not_replace_the_lock() {
    let p = Project::new("conflict");
    lock(&p.path(), Create, ROOTS, &p.candidates()).unwrap();
    let before = p.saved();
    p.version("base", "2.0.0");
    p.edit("triple.kfp", "scale-base 1", "scale-base 2");
    let err = lock(&p.path(), Update, ROOTS, &p.candidates()).unwrap_err();
    for hint in [
        "scale-double -> scale-base",
        "scale-triple -> scale-base",
        "1.0.0",
        "2.0.0",
    ] {
        assert!(err.contains(hint), "{err}");
    }
    assert_eq!(p.saved(), before);
    p.edit("triple.kfp", "scale-base 2", "scale-base 1");
    p.edit(
        "base.kfp",
        "base.kf",
        "base.kf\nrequires scale-double 1.0.0 Double",
    );
    let err = lock(&p.path(), Update, ROOTS, &p.candidates()).unwrap_err();
    assert!(
        err.contains("cycle") && err.contains("scale-double") && err.contains("scale-base"),
        "{err}"
    );
    assert_eq!(p.saved(), before);
}

#[test]
fn stale_sources_manifests_and_lock_edits_fail_closed() {
    let p = Project::new("stale");
    assert!(lock(&p.path(), Locked, ROOTS, &p.candidates()).is_err());
    assert!(!p.path().exists());
    lock(&p.path(), Create, ROOTS, &p.candidates()).unwrap();
    for (file, extra) in [("base.kf", "\\ note"), ("base.kfp", "# note")] {
        let before = p.saved();
        let path = p.0.join(file);
        fs::write(
            &path,
            format!("{}{}", fs::read_to_string(&path).unwrap(), extra),
        )
        .unwrap();
        let err = lock(&p.path(), Locked, ROOTS, &p.candidates()).unwrap_err();
        assert!(err.contains("scale-base"), "{err}");
        assert_eq!(p.saved(), before);
        lock(&p.path(), Update, ROOTS, &p.candidates()).unwrap();
        assert_ne!(p.saved(), before);
    }
    let changed = p.saved().replace("public Base", "public Other");
    fs::write(p.path(), &changed).unwrap();
    assert!(lock(&p.path(), Locked, ROOTS, &p.candidates()).is_err());
    assert_eq!(p.saved(), changed);
}

#[test]
fn try_an_older_consumer_when_the_newest_has_incompatible_dependencies() {
    let p = Project::new("backtrack");
    p.version("double", "1.1.0");
    p.edit("double-1.1.0.kfp", "scale-base 1", "scale-base 2");
    p.version("base", "2.0.0");
    let r = resolve(ROOTS, &p.candidates()).unwrap();
    assert!(r.lock_text().contains("package scale-double 1.0.0 "));
    assert!(!r.lock_text().contains("2.0.0"));
    let mut repeated = p.candidates();
    repeated.push(p.0.join("base.kfp"));
    assert!(resolve(ROOTS, &repeated).unwrap_err().contains("duplicate"));
}

#[test]
fn published_lock_is_reusable_and_binds_every_byte() {
    let files = ["triple", "base", "double"].map(|name| format!("examples/library/{name}.kfp"));
    let path = std::path::Path::new("examples/library/kforth.lock");
    let snapshot = lock(path, Locked, ROOTS, &files).unwrap();
    assert_eq!(snapshot.lock_text(), fs::read_to_string(path).unwrap());
    assert_eq!(
        snapshot
            .lock_text()
            .matches("  requires scale-base 1.0.0 Base\n")
            .count(),
        2
    );
}

#[test]
fn caret_respects_zero_major_and_is_never_a_release_number() {
    let p = Project::new("zero");
    for release in ["0.0.2", "0.0.3", "0.3.1", "0.3.8", "0.4.0"] {
        p.version("base", release);
    }
    p.edit("double.kfp", "scale-base 1.0.0", "scale-base ^0.3.1");
    let resolve_double = || resolve(&["scale-double"], &p.candidates());
    assert!(
        resolve_double()
            .unwrap()
            .lock_text()
            .contains("scale-base 0.3.8 ")
    );
    p.edit("double.kfp", "^0.3.1", "^0.0.2");
    assert!(
        resolve_double()
            .unwrap()
            .lock_text()
            .contains("scale-base 0.0.2 ")
    );
    p.edit("double.kfp", "version 1.0.0", "version ^1.0.0");
    assert!(resolve_double().is_err());
}

#[test]
fn snapshots_exclude_unreachable_sources_and_capture_private_bytes() {
    let p = Project::new("private");
    p.edit(
        "double.kfp",
        "double.kf",
        "double.kf\nprivate Local local.kf",
    );
    let local = p.0.join("local.kf");
    fs::write(&local, "module: Local ;module").unwrap();
    fs::remove_file(p.0.join("triple.kf")).unwrap();
    let roots = ["scale-double"];
    let result = lock(&p.path(), Create, &roots, &p.candidates()).unwrap();
    assert_eq!(result.packages().len(), 2);
    assert!(
        result
            .assemble("use: Local")
            .unwrap_err()
            .contains("direct")
    );
    fs::write(&local, "module: Local ;module ").unwrap();
    assert!(lock(&p.path(), Locked, &roots, &p.candidates()).is_err());
    fs::remove_file(p.0.join("base.kf")).unwrap();
    let program = result
        .assemble("use: Double : main ( -- i32 ) 4 scale ;")
        .unwrap();
    assert_eq!(
        Session::default()
            .run_with_libraries(&program, &[])
            .unwrap(),
        "[ 8 ]"
    );
    assert!(lock(&p.path(), Update, &roots, &p.candidates()).is_err());
    assert_eq!(p.saved(), result.lock_text());
}

#[test]
fn lock_modes_refuse_unrelated_files_and_oversize_input() {
    let p = Project::new("limits");
    let path = p.path();
    let files = p.candidates();
    assert!(lock(&path, Update, ROOTS, &files).is_err());
    fs::write(&path, "unrelated").unwrap();
    for mode in [Create, Update, Locked] {
        assert!(lock(&path, mode, ROOTS, &files).is_err());
        assert_eq!(p.saved(), "unrelated");
    }
    fs::write(&path, vec![b'x'; 4 * 1024 * 1024 + 1]).unwrap();
    let err = lock(&path, Locked, ROOTS, &files).unwrap_err();
    assert!(err.contains("4 MiB"), "{err}");
    assert!(
        resolve(ROOTS, &vec![files[0].clone(); 129])
            .unwrap_err()
            .contains("128")
    );
}
