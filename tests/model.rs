#![cfg(not(target_arch = "wasm32"))]
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    process::{Command, Output},
    thread,
    time::Duration,
};

const SECRET: &str = "private-test-key";
fn exercise(protocol: &str) {
    let dir = std::env::temp_dir().join(format!("kf-model-{}-{protocol}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let endpoint = format!("http://{}/chat", listener.local_addr().unwrap());
    let config = format!(
        "provider = \"{protocol}\"\nendpoint = \"{endpoint}\"\nmodel = \"unit\"\nkey_env = \"TEST_KEY\"\n"
    );
    let path = dir.join("kforth.solve.toml");
    fs::write(&path, &config).unwrap();
    let source = dir.join("goal.kf");
    let lock = dir.join("kforth.solve.lock");
    let trust = format!("{protocol} {endpoint} unit TEST_KEY");
    let run = |flags: &[&str], policy: &str| {
        let r = Command::new(env!("CARGO_BIN_EXE_kforth"))
            .current_dir(&dir)
            .env("TEST_KEY", SECRET)
            .env_remove("KFORTH_MODEL")
            .env("KFORTH_MODEL_TRUST", policy)
            .args(["solve", "goal.kf"])
            .args(flags)
            .output()
            .unwrap();
        for bytes in [&r.stdout, &r.stderr] {
            assert!(!String::from_utf8_lossy(bytes).contains(SECRET));
        }
        r
    };
    fs::write(&source, "goal: f ( i32 -- i32 ) using: 1+ T{ 4 f -> 5 }T ;").unwrap();
    assert!(run(&["--model"], &trust).status.success());
    fs::write(&source, "goal: f ( i32 -- i32 ) using: + T{ 4 f -> 11 }T ;").unwrap();
    for flags in [&[][..], &["--offline"], &["--model", "--offline"]] {
        assert!(!run(flags, &trust).status.success())
    }
    for spoof in [
        "",
        &trust.replace("TEST_KEY", "OTHER"),
        &trust.replace("unit", "evil"),
        &trust.replace("/chat", "/other"),
    ] {
        let r = run(&["--model"], spoof);
        assert!(
            !r.status.success() && String::from_utf8_lossy(&r.stderr).contains("trust"),
            "{r:?}"
        );
    }
    let missing = Command::new(env!("CARGO_BIN_EXE_kforth"))
        .current_dir(&dir)
        .env_remove("TEST_KEY")
        .env_remove("KFORTH_MODEL")
        .env("KFORTH_MODEL_TRUST", &trust)
        .args(["solve", "goal.kf", "--model"])
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains("0 HTTP calls"),
        "{missing:?}"
    );
    assert!(listener.accept().is_err());
    let mut profiled =
        format!("[models.fixture]\n{config}max_tokens=48\nprices={{input_nusd=3,output_nusd=7}}\n");
    if protocol == "openai" {
        profiled.push_str("legacy_max_tokens=true\nomit_temperature=true\n");
    }
    fs::write(&path, profiled).unwrap();
    let exchange = |replies: Vec<(u16, &str)>, interactive: bool| -> Output {
        thread::scope(|scope| {
            let host=scope.spawn(||{
                for &(code,body) in &replies {
                    let mut stream=(0..300).find_map(|_|{thread::sleep(Duration::from_millis(10));listener.accept().ok()}).expect("no model request").0;
                    stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                    let mut req=vec![];
                    let mut buf=[0;4096];
                    loop{
                        let n=stream.read(&mut buf).unwrap();assert!(n>0);
                        req.extend(&buf[..n]);
                        let txt=String::from_utf8_lossy(&req).to_lowercase();
                        if let Some((head,data))=txt.split_once("\r\n\r\n"){
                            let len:usize=head.split_once("content-length: ").unwrap().1.lines().next().unwrap().parse().unwrap();
                            if data.len()>=len {
                                assert!(head.contains(if protocol=="openai"{"authorization: bearer private-test-key"}else{"x-api-key: private-test-key"}));
                                let sent: serde_json::Value = serde_json::from_str(data).unwrap();
                                assert_eq!(sent["max_tokens"],48);
                                assert!(sent.get("max_completion_tokens").is_none());
                                assert_eq!(sent.get("temperature").is_none(),protocol=="openai");
                                assert!(!data.contains(SECRET));break
                            }
                        }
                    }
                    write!(stream,"HTTP/1.1 {code} Reply\r\nLocation: {endpoint}/redirect\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
                }
            });
            let r = if interactive {
                let mut child = Command::new(env!("CARGO_BIN_EXE_kforth"))
                    .args(["repl", "--project", dir.to_str().unwrap()])
                    .env("TEST_KEY", SECRET)
                    .env("KFORTH_MODEL_TRUST", &trust)
                    .env("KFORTH_MODEL", "unused")
                    .stdin(std::process::Stdio::piped())
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .spawn()
                    .unwrap();
                child.stdin.take().unwrap().write_all(b"12\ngoal: bump ( i32 -- i32 ) \"add seven\" using: + T{ 4 bump -> 11 }T ;\n.ai bump fixture\ngoals\n4 bump\n").unwrap();
                child.wait_with_output().unwrap()
            } else {
                run(&["--model", "fixture"], &trust)
            };
            host.join().unwrap();
            r
        })
    };
    let reply = if protocol == "openai" {
        r#"{"model":"unit-1","usage":{"prompt_tokens":20,"completion_tokens":2},"choices":[{"finish_reason":"stop","message":{"content":"7 +"}}]}"#
    } else {
        r#"{"model":"unit-1","usage":{"input_tokens":20,"output_tokens":2},"stop_reason":"end_turn","content":[{"type":"text","text":"7 +"}]}"#
    };

    assert!(
        Command::new(env!("CARGO_BIN_EXE_kforth"))
            .args(["project", "init"])
            .current_dir(&dir)
            .output()
            .unwrap()
            .status
            .success()
    );
    let failure = exchange(vec![(400, "bad request")], true);
    assert!(String::from_utf8_lossy(&failure.stdout).contains("bump · open"));
    let interactive_reply = if protocol == "openai" {
        r#"{"choices":[{"message":{"content":"`7 +`","tool_calls":[]},"finish_reason":"stop"}]}"#
    } else {
        r#"{"content":[{"type":"text","text":"```forth\n7 +\n```"}],"stop_reason":"end_turn"}"#
    };
    let interactive = exchange(vec![(200, interactive_reply)], true);
    let output = String::from_utf8_lossy(&interactive.stdout);
    assert!(
        output.contains("bump · accepted") && output.contains("[ 12, 11 ]"),
        "{output}"
    );
    assert!(!String::from_utf8_lossy(&interactive.stderr).contains(SECRET));
    let r = exchange(vec![(200, reply)], false);
    assert!(r.status.success(), "{r:?}");
    let event: serde_json::Value = serde_json::from_slice(&r.stderr).unwrap();
    assert_eq!(event["returned_model"], "unit-1");
    assert_eq!(event["estimated_nusd"], 74);
    assert_eq!(event["endpoint"], endpoint);
    assert_eq!(event["generation"]["max_tokens"], 48);
    assert_eq!(event["prompt_sha256"].as_str().unwrap().len(), 64);
    let saved = fs::read_to_string(&lock).unwrap();
    assert!(saved.contains("7 +") && saved.contains("unit") && !saved.contains(SECRET));
    for code in [307, 401, 429, 500] {
        assert!(!exchange(vec![(code, SECRET)], false).status.success());
        assert!(listener.accept().is_err());
    }
    let wrong = reply.replace("7 +", "8 +");
    let failed = exchange(vec![(200, &wrong); 8], false);
    assert!(
        String::from_utf8_lossy(&failed.stderr).contains("8 HTTP calls"),
        "{failed:?}"
    );
    assert!(
        !exchange(vec![(200, &reply.replace("7 +", SECRET))], false)
            .status
            .success()
    );
    let encoded = reply.replace("7 +", r"private-test-\u006bey");
    let leak = exchange(vec![(200, &encoded)], false);
    assert!(String::from_utf8_lossy(&leak.stderr).contains("credential in model response"));
    fs::write(&path, format!(r#"{config}api_key = "{SECRET}""#)).unwrap();
    assert!(!run(&["--model"], &trust).status.success());
    assert!(listener.accept().is_err());
    assert_eq!(fs::read_to_string(lock).unwrap(), saved);
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn native_permission_and_limits() {
    exercise("openai");
    exercise("anthropic");
}

#[test]
fn cancellation_while_waiting_for_a_reply_discards_it() {
    use kforth::synth::{
        self,
        model::{Protocol, Transport},
    };
    use std::cell::Cell;
    struct Delayed<'a>(&'a Cell<bool>);
    impl Transport for Delayed<'_> {
        fn settings(&self) -> (Protocol, &str, u32) {
            (Protocol::Openai, "delayed", 48)
        }
        fn send(&mut self, _: &[u8]) -> Result<Vec<u8>, String> {
            self.0.set(true);
            Ok(br#"{"choices":[{"finish_reason":"stop","message":{"content":"7 +"}}]}"#.to_vec())
        }
    }
    let source = "goal: f ( i32 -- i32 ) using: + T{ 4 f -> 11 }T ;";
    let old = synth::solve(source, None, None, Some("7 +"), 0, || false).unwrap();
    let flag = Cell::new(false);
    let result = synth::model::solve(
        source,
        Some(&old.lock),
        None,
        1,
        || flag.get(),
        &mut Delayed(&flag),
    );
    assert!(flag.get());
    assert!(result.is_err_and(|msg| msg.contains("cancelled")));
    synth::Solutions::open(source, Some(&old.lock))
        .unwrap()
        .verify(source)
        .unwrap();
}

#[test]
fn named_profiles_require_opt_in_and_preserve_the_trust_pin() {
    let dir = std::env::temp_dir().join(format!("kf-profiles-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let endpoint = "http://127.0.0.1:11434/v1/chat/completions";
    let config = format!(
        "[models.local]\nprovider='openai'\nendpoint='{endpoint}'\nmodel='qwen3:8b'\nkey_env='OLLAMA_API_KEY'\n"
    );
    fs::write(dir.join("kforth.solve.toml"), &config).unwrap();
    fs::write(
        dir.join("goal.kf"),
        "goal: f ( i32 -- i32 ) using: 1+ T{ 4 f -> 5 }T ;",
    )
    .unwrap();
    let run = |args: &[&str], default: &str| {
        Command::new(env!("CARGO_BIN_EXE_kforth"))
            .current_dir(&dir)
            .env("KFORTH_MODEL", default)
            .env(
                "KFORTH_MODEL_TRUST",
                format!("openai {endpoint} qwen3:8b OLLAMA_API_KEY"),
            )
            .env_remove("OLLAMA_API_KEY")
            .args(["solve", "goal.kf"])
            .args(args)
            .output()
            .unwrap()
    };
    for (flags, default) in [
        (&["--model", "local"][..], "unknown"),
        (&["--model"], "local"),
        (&["--offline"], "unknown"),
        (&[], "unknown"),
    ] {
        let output = run(flags, default);
        assert!(output.status.success(), "{output:?}");
    }
    for flags in [
        &["--model", "unknown"][..],
        &["--model", "local", "--offline"],
    ] {
        assert!(!run(flags, "local").status.success());
    }
    fs::write(
        dir.join("kforth.solve.toml"),
        config.replace("qwen3:8b", "other"),
    )
    .unwrap();
    assert!(String::from_utf8_lossy(&run(&["--model", "local"], "local").stderr).contains("trust"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn inspect_checks_declared_capabilities_without_a_completion() {
    let dir = std::env::temp_dir().join(format!("kf-inspect-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let cfg = format!(
        "[models.local]\nprovider='openai'\nendpoint='{base}/chat/completions'\nmodel='qwen3:8b'\nkey_env='TEST_KEY'\nlegacy_max_tokens=true\nmax_tokens=48"
    );
    let path = dir.join("kforth.solve.toml");
    fs::write(&path, &cfg).unwrap();
    let run = |args: &[&str], pin: &str| {
        Command::new(env!("CARGO_BIN_EXE_kforth"))
            .current_dir(&dir)
            .env("TEST_KEY", SECRET)
            .env("KFORTH_MODEL_TRUST", pin)
            .args(["model", "inspect", "local"])
            .args(args)
            .output()
            .unwrap()
    };
    let offline = run(&[], "");
    assert!(offline.status.success(), "{offline:?}");
    assert!(String::from_utf8_lossy(&offline.stdout).contains("max_tokens"));
    let pin = format!("openai {base}/models qwen3:8b TEST_KEY");
    assert!(
        !run(
            &["--check-access"],
            &pin.replace("/models ", "/chat/completions ")
        )
        .status
        .success()
    );
    let mixed = format!(
        "openai {base}/models other TEST_KEY\nopenai {base}/chat/completions qwen3:8b TEST_KEY"
    );
    let refusal = run(&["--check-access"], &mixed);
    assert!(String::from_utf8_lossy(&refusal.stderr).contains("model trust mismatch"));
    thread::scope(|s| {
        let pins = format!("openai {base}/chat/completions qwen3:8b TEST_KEY\r\n{pin}\r\n");
        let child = s.spawn(move || run(&["--check-access"], &pins));
        listener.set_nonblocking(true).unwrap();
        let mut stream = (0..200)
            .find_map(|_| {
                thread::sleep(Duration::from_millis(10));
                listener.accept().ok()
            })
            .expect("missing discovery GET")
            .0;
        let mut line = String::new();
        let mut reader = std::io::BufReader::new(&stream);
        std::io::BufRead::read_line(&mut reader, &mut line).unwrap();
        assert_eq!(line, "GET /v1/models HTTP/1.1\r\n");
        loop {
            line.clear();
            std::io::BufRead::read_line(&mut reader, &mut line).unwrap();
            if line == "\r\n" {
                break;
            }
        }
        let body = r#"{"data":[{"id":"qwen3:8b"}]}"#;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        assert!(child.join().unwrap().status.success());
    });
    fs::write(
        &path,
        cfg.replace("provider='openai'", "provider='anthropic'"),
    )
    .unwrap();
    assert!(!run(&[], "").status.success());
    fs::remove_dir_all(dir).unwrap();
}
