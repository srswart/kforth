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
        .env("KFORTH_MODEL_TRUST", &trust)
        .args(["solve", "goal.kf", "--model"])
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains("0 HTTP calls"),
        "{missing:?}"
    );
    assert!(listener.accept().is_err());
    let check = |replies: Vec<(u16, &str)>| -> Output {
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
                                assert!(!data.contains(SECRET));break
                            }
                        }
                    }
                    write!(stream,"HTTP/1.1 {code} Reply\r\nLocation: {endpoint}/redirect\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
                }
            });
            let r = run(&["--model"], &trust);
            host.join().unwrap();
            r
        })
    };
    let reply = if protocol == "openai" {
        r#"{"choices":[{"finish_reason":"stop","message":{"content":"7 +"}}]}"#
    } else {
        r#"{"stop_reason":"end_turn","content":[{"type":"text","text":"7 +"}]}"#
    };
    let r = check(vec![(200, reply)]);
    assert!(r.status.success(), "{r:?}");
    let saved = fs::read_to_string(&lock).unwrap();
    assert!(saved.contains("7 +") && saved.contains("unit") && !saved.contains(SECRET));
    for code in [307, 401, 429, 500] {
        assert!(!check(vec![(code, SECRET)]).status.success());
        assert!(listener.accept().is_err());
    }
    let wrong = reply.replace("7 +", "8 +");
    let failed = check(vec![(200, &wrong); 8]);
    assert!(
        String::from_utf8_lossy(&failed.stderr).contains("8 HTTP calls"),
        "{failed:?}"
    );
    assert!(
        !check(vec![(200, &reply.replace("7 +", SECRET))])
            .status
            .success()
    );
    let encoded = reply.replace("7 +", r"private-test-\u006bey");
    let leak = check(vec![(200, &encoded)]);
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
