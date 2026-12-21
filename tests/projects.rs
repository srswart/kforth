use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Command, Output, Stdio},
};

struct Lab(PathBuf);

impl Lab {
    fn new(label: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("kforth projects {} {label}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        for name in ["base", "double", "triple", "combined", "difference"] {
            for ext in ["kf", "kfp"] {
                let file = format!("{name}.{ext}");
                let src = PathBuf::from("examples/library").join(&file);
                if src.exists() {
                    fs::copy(src, dir.join(file)).unwrap();
                }
            }
        }
        Self(dir)
    }
    fn cmd(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kforth"));
        cmd.current_dir(&self.0)
            .env("PATH", "")
            .env_remove("CARGO")
            .args(args);
        cmd
    }
    fn ok(&self, args: &[&str]) -> String {
        let out = self.cmd(args).output().unwrap();
        assert!(
            out.status.success() && out.stderr.is_empty(),
            "{args:?}: {out:?}"
        );
        String::from_utf8(out.stdout).unwrap()
    }
    fn fails(&self, args: &[&str], hint: &str) {
        let out = self.cmd(args).output().unwrap();
        assert!(
            !out.status.success()
                && out.stdout.is_empty()
                && String::from_utf8_lossy(&out.stderr).contains(hint),
            "{args:?}: {out:?}"
        );
    }
    fn create(&self, dir: &str, caller: &str) {
        self.ok(&["project", "init", dir, caller]);
        self.ok(&["project", "add", dir, "../triple.kfp", "../double.kfp"]);
        self.ok(&["project", "add", dir, "--dependency", "../base.kfp"]);
        self.ok(&["project", "lock", dir]);
    }
    fn repl(&self, args: &[&str], input: &str) -> Output {
        let mut child = self
            .cmd(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }
}
impl Drop for Lab {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn explicit_projects_work_in_another_directory_without_ambient_discovery() {
    let lab = Lab::new("selection");
    lab.create("a project", "../combined.kf");
    let expected = include_str!("../examples/library/kforth.lock");
    assert_eq!(lab.ok(&["project", "inspect", "a project"]), expected);
    assert!(
        lab.ok(&["check", "--project", "a project"])
            .contains("combined.kf")
    );
    lab.fails(&["check", "combined.kf"], "Double");
    lab.ok(&[
        "check",
        "combined.kf",
        "--lib",
        "base.kf",
        "--lib",
        "double.kf",
        "--lib",
        "triple.kf",
    ]);
    for args in [
        &["check", "--project", "absent", "--lib", "missing"][..],
        &["build", "--project", "absent", "--stdlib", "numeric"],
        &["repl", "--project", "absent", "--project", "a project"],
        &["check", "--bundle", "x.kfb"],
        &["check", "--project", "a project", "--lock", "other"],
        &["check", "combined.kf", "--project", "a project"],
    ] {
        lab.fails(args, "Usage");
    }
    lab.fails(&["project", "lock", "a project"], "exists");
    lab.fails(
        &["project", "init", "a project", "../difference.kf"],
        "exists",
    );
    assert_eq!(lab.ok(&["project", "inspect", "a project"]), expected);
}

#[test]
fn only_the_consumer_that_updates_changes_its_selection() {
    let lab = Lab::new("pins");
    lab.create("a", "../combined.kf");
    lab.create("b", "../difference.kf");
    let old = lab.ok(&["project", "inspect", "b"]);
    let new = lab.0.join("new");
    fs::create_dir(&new).unwrap();
    for f in ["double.kfp", "double.kf"] {
        let s = fs::read_to_string(lab.0.join(f))
            .unwrap()
            .replace("version 1.0.0", "version 1.1.0")
            .replace("2 Base::Factor", "5 Base::Factor");
        fs::write(new.join(f), s).unwrap();
    }
    for dir in ["a", "b"] {
        lab.ok(&["project", "add", dir, "../new/double.kfp"]);
        assert_eq!(lab.ok(&["project", "inspect", dir]), old);
    }
    lab.ok(&["project", "update", "a"]);
    assert!(
        lab.ok(&["project", "inspect", "a"])
            .contains("package scale-double 1.1.0 ")
    );
    assert_eq!(lab.ok(&["project", "inspect", "b"]), old);
    // A third consumer reuses the caller itself with the old selection.
    lab.create("c", "../combined.kf");
    let build = |dir: &str| lab.ok(&["build", "--project", dir, "--target", "wasm-direct"]);
    let old_path = build("c");
    let new_path = build("a");
    assert_ne!(old_path, new_path);
    assert_ne!(
        fs::read(old_path.trim()).unwrap(),
        fs::read(new_path.trim()).unwrap()
    );
    for (dir, answer) in [("a", "[ 32 ]\n"), ("b", "[ 4 ]\n")] {
        let out = lab.repl(&["repl", "--project", dir], "main\n");
        assert_eq!(out.stdout, answer.as_bytes(), "{out:?}");
    }
}

#[test]
fn a_stale_lock_cannot_publish_an_old_artifact_or_replace_a_running_session() {
    let lab = Lab::new("rollback");
    lab.create("app", "../combined.kf");
    let build = ["build", "--project", "app", "--target", "wasm-direct"];
    let path = lab.ok(&build);
    let old = fs::read(path.trim()).unwrap();
    let lock = lab.0.join("app/kforth.lock");
    let saved = fs::read(&lock).unwrap();
    let mut child = lab
        .cmd(&["repl", "--project", "app"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut stdin = child.stdin.take().unwrap();
    writeln!(stdin, "7").unwrap();
    let mut line = String::new();
    stdout.read_line(&mut line).unwrap();
    assert_eq!(line, "[ 7 ]\n");
    fs::write(
        lab.0.join("base.kf"),
        include_str!("../examples/library/base.kf").replace("Factor.n *", "Factor.n +"),
    )
    .unwrap();
    writeln!(stdin, ".reload\n.s\n4 combined").unwrap();
    drop(stdin);
    let lines = stdout.lines().collect::<Result<Vec<_>, _>>().unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("stale lock"),
        "{out:?}"
    );
    assert_eq!(lines, ["[ 7 ]", "[ 7, 20 ]"]);
    lab.fails(&build, "stale lock");
    lab.fails(&["check", "--project", "app"], "stale lock");
    lab.fails(&["project", "bundle", "app", "bad.kfb"], "stale lock");
    assert!(!lab.0.join("bad.kfb").exists());
    assert_eq!(fs::read(lock).unwrap(), saved);
    assert_eq!(fs::read(path.trim()).unwrap(), old);
}

#[test]
fn a_bundle_works_without_the_checkout_and_later_imports_obey_root_visibility() {
    let lab = Lab::new("bundle");
    lab.create("app", "../combined.kf");
    let pack = ["project", "bundle", "app", "app.kfb"];
    lab.ok(&pack);
    lab.fails(&pack, "exists");
    fs::remove_file(lab.0.join("base.kf")).unwrap();
    let options = ["--bundle", "app.kfb", "--lock", "app/kforth.lock"];
    assert_eq!(
        lab.ok(&[
            "project",
            "inspect",
            "--bundle",
            "app.kfb",
            "--lock",
            "app/kforth.lock"
        ]),
        include_str!("../examples/library/kforth.lock")
    );
    for verb in ["check", "build"] {
        let mut args = vec![verb];
        args.extend(options);
        if verb == "build" {
            args.extend(["--target", "wasm-direct"]);
        }
        lab.ok(&args);
    }
    let out = lab.repl(
        &["repl", "--bundle", "app.kfb", "--lock", "app/kforth.lock"],
        ".s\n4 combined\nuse: bASE\nmodule: Sneak\n use: Base\n;module\n.s\n.reload\nmain\n",
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stderr)
            .matches("direct")
            .count(),
        2,
        "{out:?}"
    );
    assert_eq!(
        out.stdout,
        b"[ ]\n[ 20 ]\n[ 20 ]\nProject reloaded\n[ 20 ]\n"
    );
    lab.fails(
        &["check", "--bundle", "app.kfb", "--lock", "app.kfb"],
        "lock",
    );
}

#[test]
fn bad_edits_and_missing_inputs_do_not_create_or_rewrite_pins() {
    let lab = Lab::new("edits");
    lab.ok(&["project", "init", "app", "../combined.kf"]);
    let path = lab.0.join("app/kforth.project");
    let original = fs::read(&path).unwrap();
    lab.fails(
        &["project", "add", "app", "../double.kfp", "../missing.kfp"],
        "missing.kfp",
    );
    assert_eq!(fs::read(&path).unwrap(), original);
    lab.ok(&["project", "add", "app", "../double.kfp"]);
    lab.fails(&["project", "lock", "app"], "scale-base");
    lab.fails(&["check", "--project", "app"], "kforth.lock");
    assert!(!lab.0.join("app/kforth.lock").exists());
    fs::write(&path, "format 1\ncaller ../combined.kf\nunknown foo\n").unwrap();
    lab.fails(&["project", "inspect", "app"], "kforth.project:3");
}

#[test]
fn project_startup_never_executes_caller_code() {
    let lab = Lab::new("entry");
    lab.create("app", "../combined.kf");
    let file = lab.0.join("combined.kf");
    let args = ["repl", "--project", "app"];
    fs::write(&file, ": main ( -- i32 ) 1 0 / ;").unwrap();
    let out = lab.repl(&args, ".s\n9\nmain\n.s\n");
    assert!(out.status.success());
    assert_eq!(out.stdout, b"[ ]\n[ 9 ]\n[ 9 ]\n");
    assert!(String::from_utf8_lossy(&out.stderr).contains("division by zero"));
    fs::write(&file, ": main ( -- i32 ) 1 ;\n7").unwrap();
    lab.fails(&args, "expected");
    fs::write(&file, "use: Base\n: main ( -- i32 ) 1 ;").unwrap();
    lab.fails(&args, "direct");
    lab.fails(&["check", "--project", "app"], "direct");
}

#[test]
fn solve_only_writes_after_success_and_reopens_stale_goals() {
    let lab = Lab::new("solve");
    let file = lab.0.join("main.kf");
    let lock = lab.0.join("kforth.solve.lock");
    let s = ": h ( i32 -- i32 ) 1+ ; goal: g ( i32 -- i32 ) using: h T{ 3 g -> 4 }T ; goal: k ( i32 -- i32 ) using: 1- T{ 3 k -> 2 }T ; : main ( -- i32 ) 4 g k ;";
    fs::write(&file, s).unwrap();
    for action in ["check", "test", "build"] {
        lab.fails(&[action, "main.kf"], "--goal g");
    }
    assert!(!lock.exists());
    let log = lab.ok(&["solve", "main.kf", "--offline", "--goal", "g"]);
    assert!(
        log.contains("warning") && log.contains("0 withheld") && log.contains("+ h"),
        "{log}"
    );
    let first = fs::read_to_string(&lock).unwrap();
    lab.fails(&["check", "main.kf"], "--goal k");
    lab.ok(&["solve", "main.kf", "--goal", "k"]);
    lab.ok(&["check", "main.kf"]);
    lab.ok(&["test", "main.kf"]);
    let both = fs::read_to_string(&lock).unwrap();
    assert!(both.starts_with(&first));
    fs::write(&file, s.replace("1+", "2*")).unwrap();
    for action in ["check", "test", "build"] {
        lab.fails(&[action, "main.kf"], "--goal g");
    }
    lab.fails(&["solve", "main.kf", "--goal", "g"], "exhausted");
    assert_eq!(fs::read_to_string(&lock).unwrap(), both);
    fs::write(&file, "goal: g ( i32 -- i32 ) ;").unwrap();
    lab.fails(&["solve", "main.kf"], "examples or a law");
    fs::write(&file, s).unwrap();
    fs::write(&lock, both.replace("body\":\"h", "body\":\"k")).unwrap();
    lab.fails(&["check", "main.kf"], "body hash");
}

#[test]
fn project_inspection_checks_both_locks() {
    let lab = Lab::new("goal-project");
    fs::write(lab.0.join("g.kf"), include_str!("../examples/goal.kf")).unwrap();
    lab.create("project", "../g.kf");
    lab.fails(&["project", "inspect", "project"], "--goal limit");
    lab.ok(&["solve", "--project", "project"]);
    lab.ok(&["project", "inspect", "project"]);
    lab.ok(&["check", "--project", "project"]);
    let out = lab.repl(&["repl", "--project", "project"], "main\n");
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("[ 10 ]"),
        "{out:?}"
    );
    lab.fails(&["project", "bundle", "project", "out.kfb"], "goal");
}

#[test]
fn starter_is_ready_to_check_test_run_and_bundle() {
    let lab = Lab::new("starter");
    for args in [&["project", "init"][..], &["project", "init", "another"]] {
        lab.ok(args);
    }
    for dir in [".", "another"] {
        lab.ok(&["check", "--project", dir]);
        let result = lab.ok(&["test", "--project", dir]);
        assert!(result.contains("passed"), "{result}");
        let out = lab.repl(&["repl", "--project", dir], "main\n");
        assert!(String::from_utf8_lossy(&out.stdout).contains("42"));
    }
    lab.fails(&["project", "init"], "already exists");
    lab.ok(&["project", "bundle", ".", "starter.kfb"]);
    lab.ok(&["check", "--bundle", "starter.kfb", "--lock", "kforth.lock"]);
    let help = lab.ok(&["project", "init", "--help"]);
    assert!(help.contains("main.kf") && !help.contains("--stdlib"));
}

#[test]
fn starter_adopts_existing_source_and_preserves_conflicting_files() {
    let lab = Lab::new("starter-conflicts");
    let dir = lab.0.join("app");
    fs::create_dir(&dir).unwrap();
    let main = dir.join("main.kf");
    let lock = dir.join("kforth.lock");
    fs::write(&lock, "existing pins").unwrap();
    lab.fails(&["project", "init", "app"], "already contains");
    assert!(!main.exists() && !dir.join("kforth.project").exists());
    assert_eq!(fs::read_to_string(&lock).unwrap(), "existing pins");
    fs::remove_file(lock).unwrap();
    fs::write(&main, ": main ( -- i32 ) 17 ;").unwrap();
    lab.ok(&["project", "init", "app"]);
    assert_eq!(fs::read_to_string(main).unwrap(), ": main ( -- i32 ) 17 ;");
    lab.ok(&["check", "--project", "app"]);
}

#[test]
fn init_installs_the_embedded_application_guide() {
    let lab = Lab::new("application-guide");
    let expected = fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/llm-guide.md")).unwrap();
    lab.ok(&["init"]);
    lab.ok(&["project", "init", "starter"]);
    lab.ok(&["init", "adopted", "../combined.kf"]);
    for subdir in [".", "starter", "adopted"] {
        assert_eq!(
            fs::read(lab.0.join(subdir).join("llm-guide.md")).unwrap(),
            expected
        );
    }
    let guide = fs::read_to_string(lab.0.join("starter/llm-guide.md")).unwrap();
    for name in [
        "prototype-contract",
        "standard-library",
        "specifications-and-synthesis",
    ] {
        let relative = format!("tech-direction/{name}.md");
        assert!(guide.contains(&format!("]({relative})")));
        assert_eq!(
            fs::read(lab.0.join("starter").join(&relative)).unwrap(),
            fs::read(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("docs")
                    .join(relative)
            )
            .unwrap()
        );
    }
    let (_, example) = guide.split_once("```forth\n").unwrap();
    let (program, _) = example.split_once("\n```").unwrap();
    fs::write(lab.0.join("starter/main.kf"), program).unwrap();
    lab.ok(&["check", "--project", "starter"]);
    assert!(
        lab.ok(&["test", "--project", "starter"])
            .contains("4 passed, 0 failed")
    );
    assert_eq!(
        lab.ok(&["init", "--help"]),
        lab.ok(&["project", "init", "--help"])
    );
    let custom = lab.0.join("custom");
    fs::create_dir_all(custom.join("tech-direction")).unwrap();
    let annotated = custom.join("tech-direction/standard-library.md");
    fs::write(&annotated, "Local vocabulary").unwrap();
    fs::write(custom.join("llm-guide.md"), "Project conventions").unwrap();
    lab.ok(&["project", "init", "custom"]);
    assert_eq!(fs::read_to_string(annotated).unwrap(), "Local vocabulary");
    assert_eq!(
        fs::read_to_string(custom.join("llm-guide.md")).unwrap(),
        "Project conventions"
    );
}
