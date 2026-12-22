//! The guest reports a stack or a language trap. An exit status alone proves neither.
use super::{Backend, build};
use kforth::{Observation, backend::Target, checker::CheckedModule, libraries};
use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub(super) fn run(
    module: &CheckedModule<'_>,
    source: &libraries::Source<'_>,
    path: &Path,
    key: &Path,
    target: Option<Backend>,
    seed: u64,
    level: kforth::optimizer::Level,
) -> Result<(), String> {
    if !module.has_tests() {
        return Err(format!("{}: no tests found", path.display()));
    }
    let report = if let Some(target) = target {
        let (_lock, artifact) = build::harness(key, module, &target, level)?;
        let widths = module.probe_arities().collect::<Vec<_>>();
        module.compare_seeded(seed, |id, tuples| {
            // Stay below the command-line size limit even for wide records.
            let count = (2000 / tuples[0].len().max(1)).max(1);
            let mut observations = vec![];
            for batch in tuples.chunks(count) {
                observations.extend(probe(&artifact, &target, id, widths[id], batch)?);
            }
            Ok(observations)
        })?
    } else {
        module.run_tests_seeded(seed)?
    };
    let summary = report.summary();
    if report.failures.is_empty() {
        println!("{summary}");
        return Ok(());
    }
    let mut messages = report
        .failures
        .into_iter()
        .map(|d| source.render(d, &path.display().to_string()))
        .collect::<Vec<_>>();
    messages.push(summary);
    Err(messages.join("\n"))
}

fn probe(
    file: &Path,
    target: &Backend,
    id: usize,
    width: usize,
    tuples: &[Vec<i32>],
) -> Result<Vec<Observation>, String> {
    let mut command = match target {
        Backend::Linux(_) | Backend::DirectArm64Macos | Backend::Rust(Target::Native) => {
            Command::new(file)
        }
        Backend::Rust(Target::Wasi) => {
            let mut c = Command::new("wasmtime");
            c.arg("run").arg(file);
            c
        }
        Backend::Rust(Target::Wasm) | Backend::DirectWasm => {
            let mut c = Command::new("node");
            c.arg("-e").arg(include_str!("run-tests.js")).arg(file);
            c
        }
    };
    command.arg(id.to_string());
    if matches!(target, Backend::Rust(Target::Wasm) | Backend::DirectWasm) {
        command.arg(width.to_string()).arg(target.name());
    }
    for tuple in tuples {
        command.arg(
            tuple
                .iter()
                .map(i32::to_string)
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    let text = invoke(command)?;
    if text.lines().count() != tuples.len() {
        return Err("test runner returned the wrong observation count".into());
    }
    if !text.ends_with('\n') {
        return Err("truncated test runner response".into());
    }
    text.lines().map(|line| decode(line, width)).collect()
}
fn decode(text: &str, width: usize) -> Result<Observation, String> {
    if let Some(reason) = text.trim().strip_prefix("trap ")
        && !reason.is_empty()
    {
        return Ok(Observation::Trap(reason.into()));
    }
    let values: Vec<i32> =
        serde_json::from_str(text).map_err(|_| "invalid test runner response")?;
    if values.len() != width {
        return Err("test runner returned the wrong stack height".into());
    }
    Ok(Observation::Stack(values))
}

fn invoke(mut command: Command) -> Result<String, String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("could not start {name} test runner: {e}"))?;
    let stdout = child.stdout.take().unwrap();
    // Drain even a result larger than the platform pipe buffer while watching
    // the external deadline. It is independent of the guest instruction budget.
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        const LIMIT: u64 = 1024 * 1024;
        stdout.take(LIMIT + 1).read_to_string(&mut text)?;
        if text.len() as u64 > LIMIT {
            return Err(std::io::Error::other("test runner output exceeds 1 MiB"));
        }
        Ok::<_, std::io::Error>(text)
    });
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if start.elapsed() > Duration::from_secs(10) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{name} test runner timed out"));
        }
        std::thread::sleep(Duration::from_millis(2));
    };
    let result = reader
        .join()
        .map_err(|_| "test runner output thread failed")?;
    if !status.success() {
        return Err(format!("{name} test runner failed ({status})"));
    }
    result.map_err(|e| e.to_string())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[test]
    fn process_failure_and_truncated_records_are_runner_errors() {
        let target = Backend::DirectArm64Macos;
        for (path, reason) in [
            ("/usr/bin/false", "runner failed"),
            ("/usr/bin/true", "observation count"),
        ] {
            let error = probe(Path::new(path), &target, 0, 0, &[vec![]]).unwrap_err();
            assert!(error.contains(reason), "{error}");
        }
        assert!(decode("trap ", 0).is_err());
        assert!(decode("[1", 1).is_err());
    }
}
