use kforth::{
    libraries::assemble,
    packages::{load, parse},
    repl::Session,
};
use std::{fs, path::PathBuf};

const BASE: &str = include_str!("../examples/library/base.kfp");
const DOUBLE: &str = include_str!("../examples/library/double.kfp");

#[test]
fn published_names_are_independent_of_package_names_and_match_explicit_files() {
    let paths = ["triple", "base", "double"].map(|n| format!("examples/library/{n}.kfp"));
    let packages = load(&paths).unwrap();
    let double = &packages[2].manifest;
    assert_eq!(double.name, "scale-double");
    assert_eq!(double.version, "1.0.0");
    assert_eq!(double.language, "0.12");
    assert_eq!(double.modules[0].path, "double.kf");
    assert!(double.modules[0].public);
    assert_eq!(double.modules[0].name, "Double");
    assert_eq!(double.requires[0].name, "scale-base");
    assert_eq!(double.requires[0].modules[0].value, "Base");
    let libs: Vec<_> = packages
        .iter()
        .flat_map(|p| p.sources.iter().map(String::as_str))
        .collect();
    let explicit = [
        include_str!("../examples/library/base.kf"),
        include_str!("../examples/library/double.kf"),
        include_str!("../examples/library/triple.kf"),
    ];
    for (caller, answer) in [
        (include_str!("../examples/library/combined.kf"), "[ 20 ]"),
        (include_str!("../examples/library/difference.kf"), "[ 4 ]"),
    ] {
        assert_eq!(
            assemble(caller, &libs).unwrap(),
            assemble(caller, &explicit).unwrap()
        );
        assert_eq!(
            Session::default()
                .run_with_libraries(caller, &libs)
                .unwrap(),
            answer
        );
    }
    assert!(load(&paths[..1]).unwrap_err().contains("scale-base"));
}

#[test]
fn bad_manifest_data_is_located_and_never_executed() {
    for (from, to, expected) in [
        ("format 1", "format 2", "format"),
        ("version 1.0.0", "version 01.0.0", "version"),
        ("version 1.0.0", "version 1.2", "version"),
        ("language 0.12", "language 0.13", "language"),
        ("language 0.12", "", "language"),
        ("scale-base", "a/b", "package"),
        ("public Base", "private Base", "public"),
        ("public Base", "public if", "module"),
        ("public Base", "public A::B", "module"),
        ("public Base", "public 9Base", "module"),
        ("base.kf", "base.kf execute", "declaration"),
        ("public Base base.kf", "1 2 + .", "declaration"),
    ] {
        let input = BASE.replace(from, to);
        let err = parse(&input).unwrap_err();
        assert!(err.message.contains(expected), "{input} {err:?}");
    }
    let text = format!(
        "# café\r\n{}  version 2.0.0\r\n",
        BASE.replace('\n', "\r\n")
    );
    let err = parse(&text).unwrap_err().render("base.kfp", &text);
    assert!(
        err.starts_with("base.kfp:7:3: error at `version`: duplicate"),
        "{err}"
    );
}

#[test]
fn paths_and_ownership_are_unambiguous_before_opening_sources() {
    for path in [
        "../base.kf",
        "/tmp/base.kf",
        "a//b.kf",
        "./b.kf",
        "a/../b.kf",
        "a/./b.kf",
        "C:/b.kf",
        "a\\b.kf",
        "bad.txt",
        "x.kf\0.kf",
    ] {
        let input = BASE.replace("base.kf", path);
        let err = parse(&input).unwrap_err();
        assert_eq!(&input[err.span], path);
        assert!(err.message.contains("path"));
    }
    for extra in [
        "private bAsE other.kf",
        "public Other BASE.kf",
        "requires second 1.0.0 base",
        "requires scale-base 1.0.0 Other",
    ] {
        assert!(parse(&format!("{BASE}{extra}\n")).is_err(), "{extra}");
    }
    assert!(parse(&format!("{DOUBLE}requires scale-base 1.0.0 More")).is_err());
}

struct Folder(PathBuf);
impl Folder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "kforth-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn write(&self, name: &str, text: &str) -> PathBuf {
        let file = self.0.join(name);
        fs::write(&file, text).unwrap();
        file
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn every_header_and_import_needs_a_declared_owner() {
    let dir = Folder::new();
    let p = dir.write("base.kfp", BASE);
    let q = dir.write("double.kfp", DOUBLE);
    dir.write("base.kf", "module: bASE ;module");
    dir.write("double.kf", "module: Double\n  use: bAsE\n;module");
    load(&[&p, &q]).unwrap();
    for (spec, hint) in [
        (
            DOUBLE.lines().take(5).collect::<Vec<_>>().join("\n"),
            "double.kf:2:8",
        ),
        (DOUBLE.replace("scale-base 1", "scale-base 2"), "1.0.0"),
        (DOUBLE.replace("1.0.0 Base", "1.0.0 Mystery"), "Mystery"),
        (
            DOUBLE
                .replace("Double", "base")
                .lines()
                .take(5)
                .collect::<Vec<_>>()
                .join("\n"),
            "duplicate module",
        ),
    ] {
        dir.write("double.kfp", &spec);
        let err = load(&[&p, &q]).unwrap_err();
        assert!(err.contains(hint), "{spec} {err}");
    }
    dir.write("double.kfp", DOUBLE);
    dir.write("double.kf", "module: Foreign ;module");
    let err = load(&[&p, &q]).unwrap_err();
    assert!(
        err.contains("double.kf:1:9") && err.contains("Double"),
        "{err}"
    );
    dir.write("double.kf", "module: Double ;module module: Hidden ;module");
    assert!(load(&[&p, &q]).unwrap_err().contains("one module"));
}

#[test]
fn private_modules_are_local_even_when_the_file_is_present() {
    let dir = Folder::new();
    let p = dir.write("base.kfp", &format!("{BASE}private Helper helper.kf\n"));
    dir.write("base.kf", "module: Base use: Helper ;module");
    dir.write("helper.kf", "module: Helper ;module");
    load(&[&p]).unwrap();
    let q = dir.write("double.kfp", &DOUBLE.replace("1.0.0 Base", "1.0.0 Helper"));
    dir.write("double.kf", "module: Double use: Helper ;module");
    let err = load(&[p, q]).unwrap_err();
    assert!(err.contains("Helper") && err.contains("public"), "{err}");
}

#[cfg(unix)]
#[test]
fn links_cannot_reach_outside_the_manifest_directory() {
    use std::os::unix::fs::symlink;
    let dir = Folder::new();
    let outside = dir.write("base.kf", "module: Base ;module");
    let root = dir.0.join("lib");
    fs::create_dir(&root).unwrap();
    symlink(outside, root.join("base.kf")).unwrap();
    symlink(&dir.0, root.join("src")).unwrap();
    for file in ["base.kf", "src/base.kf"] {
        let path = dir.write("lib/base.kfp", &BASE.replace("base.kf", file));
        let err = load(&[path]).unwrap_err();
        assert!(
            err.contains("base.kfp:5:13") && err.contains("link"),
            "{err}"
        );
    }
}

#[test]
fn each_required_name_must_come_from_the_named_provider() {
    let dir = Folder::new();
    let base = dir.write("base.kfp", BASE);
    dir.write("base.kf", "module: Base ;module");
    let more = dir.write(
        "more.kfp",
        &BASE.replace("base", "more").replace("Base", "More"),
    );
    dir.write("more.kf", "module: More ;module");
    let double = dir.write(
        "double.kfp",
        &DOUBLE.replace("1.0.0 Base", "1.0.0 Base More"),
    );
    dir.write("double.kf", "module: Double use: More ;module");
    let err = load(&[&base, &more, &double]).unwrap_err();
    assert!(
        err.contains("double.kfp:6:32") && err.contains("scale-base"),
        "{err}"
    );
    dir.write(
        "double.kfp",
        &format!("{DOUBLE}requires scale-more 1.0.0 More\n"),
    );
    load(&[base, more, double]).unwrap();
}

#[test]
fn a_package_shares_a_source_budget_and_ignores_unlisted_files() {
    let dir = Folder::new();
    fs::create_dir(dir.0.join("src")).unwrap();
    let spec = format!(
        "{}private Extra extra.kf",
        BASE.replace("base.kf", "src/base.kf")
    );
    let manifest = dir.write("test.kfp", &spec);
    dir.write("src/base.kf", "module: Base ;module");
    dir.write("unlisted.kf", "module: Base ;module");
    let n = 65536 - "module: Base ;module".len();
    for bytes in [n, n + 1] {
        dir.write(
            "extra.kf",
            &format!("{:width$}", "module: Extra ;module", width = bytes),
        );
        let result = load(&[&manifest]);
        if bytes == n {
            assert_eq!(result.unwrap()[0].sources.len(), 2);
        } else {
            assert!(result.unwrap_err().contains("64 KiB"));
        }
    }
}
