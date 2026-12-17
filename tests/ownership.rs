use kforth::{
    backend::{Target, emit},
    check,
};
use std::{fs, process::Command};

#[test]
fn generated_rust_preserves_text_and_only_clones_on_request() {
    let source = concat!(
        include_str!("fixtures/owned.kf"),
        r#": literal ( -- String ) "é \n {x} \u{41}" string ;"#,
    );
    let mut rust = emit(&check(source).unwrap(), Target::Native)
        .unwrap()
        .source;
    assert_eq!(rust.matches(".clone()").count(), 1);
    assert_eq!(rust.matches("drop(").count(), 2);
    // Exercise private String results without widening the host ABI.
    rust.push_str(
        r#"
        #[test]
        fn strings() {
            assert_eq!(word_0(String::from("Hi")), "Hi!");
            assert_eq!(word_1(String::from("Hi")), "Hi");
            assert_eq!(word_4(), "é \\n {x} \\u{41}");
        }
    "#,
    );
    let dir = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("strings-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let binary = dir.join(format!("check{}", std::env::consts::EXE_SUFFIX));
    fs::write(dir.join("program.rs"), rust).unwrap();
    let compiler = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let result = Command::new(compiler)
        .current_dir(&dir)
        .args(["--test", "--edition=2024", "program.rs", "-o"])
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let result = Command::new(&binary).output().unwrap();
    assert!(result.status.success(), "{result:?}");
    fs::remove_dir_all(dir).unwrap();
}
