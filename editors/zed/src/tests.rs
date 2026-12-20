use super::*;

#[test]
fn missing_binary_and_project_shadowing_are_actionable() {
    let root = "/home/me/repo";
    assert!(binary(root, None, None).unwrap_err().contains("install.py"));
    assert!(binary(root, None, Some(format!("{root}/bin/kforth"))).is_err());
    assert!(binary(root, Some("./kforth".into()), None).is_err());
    assert_eq!(
        binary(root, None, Some("/home/me/tools/kforth".into())).unwrap(),
        "/home/me/tools/kforth"
    );
}

#[test]
fn use_exact_uris_and_read_shared_libraries_once() {
    let mut reads = vec![];
    let options = attachments(
        "/my files/é",
        r##"{"a.kf":["lib/#.kf"],"b.kf":["lib/#.kf"]}"##,
        |p| {
            reads.push(p.to_owned());
            Ok("module: M ;module".to_owned())
        },
    )
    .unwrap();
    assert_eq!(reads, ["lib/#.kf"]);
    let uri = "file:///my%20files/%C3%A9/lib/%23.kf";
    assert_eq!(options["sources"][uri], "module: M ;module");
    assert_eq!(
        options["libraries"]["file:///my%20files/%C3%A9/a.kf"][0],
        uri
    );
    assert_eq!(
        file_uri(r"C:\Forth Work", "lib.kf").unwrap(),
        "file:///C:/Forth%20Work/lib.kf"
    );
}

#[test]
fn restrict_attachment_paths_and_bound_launch_size() {
    for bad in [
        "../x.kf",
        "sub/../x.kf",
        "/absolute.kf",
        r"..\x.kf",
        "C:/x.kf",
        "config.toml",
    ] {
        assert!(file_uri("/repo", bad).is_err(), "{bad}");
    }
    assert!(attachments("/repo", r#"{"a.kf":["b.kf"]}"#, |_| Ok(" ".repeat(65537))).is_err());
    assert!(attachments("/repo", "[]", |_| unreachable!()).is_err());
}

#[test]
fn launch_never_forwards_process_options() {
    let tasks: Value = serde_json::from_str(include_str!("../../../.zed/debug.json")).unwrap();
    for mut task in tasks.as_array().unwrap().iter().cloned() {
        task["command"] = json!("/bin/false");
        let config = launch(&task).unwrap();
        assert_eq!(config["program"], task["program"]);
        assert_eq!(config["libraries"], task["libraries"]);
        assert_eq!(config["stopOnEntry"], true);
        assert!(config.get("command").is_none());
    }
    for bad in [
        json!({"request":"attach"}),
        json!({"request":"launch","program":"a.wasm"}),
        json!({"request":"launch","program":"a.kf","target":"native"}),
    ] {
        assert!(launch(&bad).is_err());
    }
}
