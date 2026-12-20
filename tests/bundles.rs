use kforth::{
    packages::{
        LockMode, Resolution,
        bundle::{self, Project},
        lock,
    },
    repl::Session,
};
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};

const LOCK: &str = include_str!("../examples/library/kforth.lock");
const COMBINED: &str = include_str!("../examples/library/combined.kf");
const DIFFERENCE: &str = include_str!("../examples/library/difference.kf");
const BASE: &str = include_str!("../examples/library/base.kf");
const BASE_PATH: &str = "sources/scale-base/base.kf";

struct Tree(PathBuf);
impl Tree {
    fn new(label: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "bundle-{label}-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap()
        ));
        fs::create_dir(&dir).unwrap();
        for file in [
            "kforth.lock",
            "base.kf",
            "double.kf",
            "triple.kf",
            "base.kfp",
            "double.kfp",
            "triple.kfp",
        ] {
            fs::copy(format!("examples/library/{file}"), dir.join(file)).unwrap();
        }
        fs::write(dir.join("other.kf"), "never include this file").unwrap();
        Self(dir)
    }
    fn snapshot(&self, reverse: bool) -> Resolution {
        let mut files = ["base", "triple", "double"].map(|name| self.0.join(format!("{name}.kfp")));
        let mut roots = ["scale-double", "scale-triple"];
        if reverse {
            files.reverse();
            roots.reverse();
        }
        lock(
            &self.0.join("kforth.lock"),
            LockMode::Locked,
            &roots,
            &files,
        )
        .unwrap()
    }
}
impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn file(path: &str, text: &str) -> String {
    format!(
        "file {path} {} {:x}\n{text}\n",
        text.len(),
        Sha256::digest(text)
    )
}

fn encoded() -> String {
    String::from_utf8(bundle::export(&Tree::new("archive").snapshot(false), COMBINED).unwrap())
        .unwrap()
}

fn run(project: &Project) -> String {
    let source = project.assemble().unwrap();
    Session::default().run_with_libraries(&source, &[]).unwrap()
}

#[test]
fn portable_in_both_orders_with_no_files_left_to_read() {
    for (caller, answer) in [(COMBINED, "[ 20 ]"), (DIFFERENCE, "[ 4 ]")] {
        let a = Tree::new("first checkout").snapshot(false);
        let b = Tree::new("elsewhere").snapshot(true);
        let bytes = bundle::export(&a, caller).unwrap();
        assert_eq!(bytes, bundle::export(&b, caller).unwrap());
        let text = std::str::from_utf8(&bytes).unwrap();
        assert_eq!(text.matches("\nfile ").count(), 8);
        assert!(text.starts_with("kforth-bundle 1\n"));
        assert!(text.contains(&file(BASE_PATH, BASE)));
        assert!(!text.contains("never include"));
        let opened = bundle::import(&bytes, LOCK).unwrap();
        assert_eq!(opened.caller(), caller);
        assert_eq!(opened.resolution().packages().len(), 3);
        assert_eq!(opened.resolution().lock_text(), LOCK);
        assert_eq!(run(&opened), answer);
        assert_eq!(
            bundle::export(opened.resolution(), opened.caller()).unwrap(),
            bytes
        );
    }
}

#[test]
fn expected_lock_protects_dependencies_even_when_entry_hashes_are_recomputed() {
    let original = encoded();
    let changed = BASE.replace("Factor.n *", "Factor.n +");
    let rewritten = original.replace(&file(BASE_PATH, BASE), &file(BASE_PATH, &changed));
    let err = bundle::import(rewritten.as_bytes(), LOCK).unwrap_err();
    assert!(
        err.contains("scale-base") && err.contains("base.kf"),
        "{err}"
    );
    let forged = LOCK.replace(
        &format!("{:x}", Sha256::digest(BASE)),
        &format!("{:x}", Sha256::digest(&changed)),
    );
    let forged_archive =
        rewritten.replace(&file("kforth.lock", LOCK), &file("kforth.lock", &forged));
    let err = bundle::import(forged_archive.as_bytes(), LOCK).unwrap_err();
    assert!(err.contains("lock"), "{err}");
    assert_eq!(
        run(&bundle::import(forged_archive.as_bytes(), &forged).unwrap()),
        "[ 13 ]"
    );
}

#[test]
fn bad_entries_never_replace_the_active_snapshot() {
    let text = encoded();
    let base = file(BASE_PATH, BASE);
    let mut project = bundle::import(text.as_bytes(), LOCK).unwrap();
    for (bad, hint) in [
        (text.replacen("Factor.n *", "Factor.n +", 1), "base.kf"),
        (text.replace("4 combined", "5 combined"), "main.kf"),
        (text.replace(&base, ""), "base.kf"),
        (text.replace(&base, &base.repeat(2)), "entry"),
        (text.replace(BASE_PATH, "../base.kf"), "entry"),
        (
            text.replace(BASE_PATH, "sources/scale-base/../base.kf"),
            "entry",
        ),
        (text.replace(BASE_PATH, "/base.kf"), "entry"),
        (text.replace(BASE_PATH, "C:\\base.kf"), "entry"),
        (
            text.replace(&format!("file {BASE_PATH}"), &format!("link {BASE_PATH}")),
            "file",
        ),
        (format!("{text}{}", file("unexpected", "extra")), "trailing"),
    ] {
        let result = bundle::import(bad.as_bytes(), LOCK).map(|next| project = next);
        let err = result.unwrap_err();
        assert!(err.contains(hint), "{err}");
        assert_eq!(run(&project), "[ 20 ]");
    }
}

#[test]
fn lengths_are_utf8_bytes_and_frames_are_bounded() {
    let r = Tree::new("sizes").snapshot(false);
    let caller = format!("\\ café 茶\n{COMBINED}");
    let data = bundle::export(&r, &caller).unwrap();
    assert_eq!(run(&bundle::import(&data, LOCK).unwrap()), "[ 20 ]");
    let text = String::from_utf8(data).unwrap();
    let header = format!("file main.kf {} ", caller.len());
    for n in ["0", "-1", "0007", "65537", "18446744073709551616"] {
        let bad = text.replace(&header, &format!("file main.kf {n} "));
        assert!(bundle::import(bad.as_bytes(), LOCK).is_err(), "{n}");
    }
    for end in [0, 1, 20, text.find("茶").unwrap() + 1, text.len() - 1] {
        assert!(bundle::import(&text.as_bytes()[..end], LOCK).is_err());
    }
    let mut invalid = text.into_bytes();
    invalid[17] = 255;
    assert!(bundle::import(&invalid, LOCK).is_err());
    assert!(bundle::export(&r, &" ".repeat(65537)).is_err());
    assert!(
        bundle::import(&vec![0; bundle::MAX_BYTES + 1], LOCK)
            .unwrap_err()
            .contains("limit")
    );
}

#[test]
fn visibility_survives_transit_and_a_caller_never_runs_on_import() {
    let r = Tree::new("visibility").snapshot(false);
    let bad = "use: Base : main ( -- i32 ) 4 2 Factor apply ;";
    assert!(bundle::export(&r, bad).unwrap_err().contains("direct"));
    let forged = encoded().replace(&file("main.kf", COMBINED), &file("main.kf", bad));
    assert!(
        bundle::import(forged.as_bytes(), LOCK)
            .unwrap_err()
            .contains("direct")
    );
    let trap = ": main ( -- i32 ) 1 0 / ;";
    let bytes = bundle::export(&r, trap).unwrap();
    let opened = bundle::import(&bytes, LOCK).unwrap();
    assert_eq!(opened.caller(), trap);
    assert!(
        Session::default()
            .run_with_libraries(&opened.assemble().unwrap(), &[])
            .unwrap_err()
            .contains("division by zero")
    );
}
