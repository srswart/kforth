#!/usr/bin/env python3
"""Build and time kforth, Rust and Python implementations against frozen checksums."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
EXPECTED = {"mandelbrot": 96849353, "gcdsum": 84622840, "xorshift": -10284706, "sieve": 2354940}
BROWSER = {"wasm", "wasm-direct"}


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def invoke(command, *, timeout, cwd=None, env=None):
    start = time.perf_counter_ns()
    try:
        p = subprocess.run(command, cwd=cwd, env=env, capture_output=True, timeout=timeout)
        status = "ok" if p.returncode == 0 else "failed"
        record = dict(status=status, exit=p.returncode, stdout=p.stdout.decode(errors="replace"),
                      stderr=p.stderr.decode(errors="replace"))
    except subprocess.TimeoutExpired as e:
        record = dict(status="timeout", exit=None, stdout=(e.stdout or b"").decode(errors="replace"),
                      stderr=(e.stderr or b"").decode(errors="replace"))
    except OSError as e:
        record = dict(status="missing_tool", exit=None, stdout="", stderr=str(e))
    record["elapsed_ns"] = time.perf_counter_ns() - start
    return record


def tool(variable, default):
    value = os.environ.get(variable, default)
    found = shutil.which(value)
    return os.path.abspath(found) if found else value


def build(name, target, work, args, report, *, compiler=None):
    source = HERE / "kf" / (name + ".kf")
    if target == "python":
        return [sys.executable, HERE / "python" / (name + ".py")]
    if target == "rust":
        artifact = work / ("rust-" + name)
        source = HERE / "rust" / (name + ".rs")
        command = [tool("RUSTC", "rustc"), "-C", "opt-level=3", "-o", artifact, source]
    else:
        if target in BROWSER:
            wrapper = work / (name + "-export.kf")
            wrapper.write_bytes(source.read_bytes() + b"\nexport : bench-run ( -- i32 ) main ;\n")
            source = wrapper
        command = [compiler or tool("KFORTH", "kforth"), "build", source, "--target", target, *args.extra]
    record = invoke(command, timeout=args.build_timeout, cwd=work)
    record.update(workload=name, target=target, source_sha256=digest(source))
    report["builds"].append(record)
    if record["status"] != "ok":
        if record["status"] == "failed":
            record["status"] = "build_failed"
        return None
    if target != "rust":
        paths = record["stdout"].splitlines()
        artifact = Path(paths[0]) if len(paths) == 1 else None
        if not artifact or not artifact.is_absolute() or not artifact.is_file():
            record["status"] = "invalid_artifact"
            return None
    record["artifact_sha256"] = digest(artifact)
    if target == "wasi":
        return [tool("WASMTIME", "wasmtime"), "run", artifact]
    if target in BROWSER:
        return [tool("NODE", "node"), HERE.parent / "tests/perf/command.mjs", artifact]
    return [artifact]


def sample(command, expected, workers, timeout):
    env = os.environ.copy()
    if workers is not None:
        env["KFORTH_WORKERS"] = str(workers)
    record = invoke(command, timeout=timeout, env=env)
    record.update(expected=expected, checksum=None)
    if record["status"] == "failed":
        record["status"] = "run_failed"
    elif record["status"] == "ok":
        output = record["stdout"].strip()
        if not re.fullmatch(r"-?[0-9]{1,11}", output):
            record["status"] = "invalid_output"
        else:
            record["checksum"] = int(output)
            if record["checksum"] != expected:
                record["status"] = "wrong_checksum"
    return record


def run_group(name, parallel, args, work, report):
    label = name + "-par" if parallel else name
    print("\n" + ("mandelbrot, two workers" if parallel else name), flush=True)
    cases = []
    for target in args.targets + ["rust"] + ([] if args.no_python else ["python"]):
        source = label if target not in ("rust", "python") else name
        command = build(source, target, work, args, report)
        if command is None:
            failure = report["builds"][-1]
            print(f"  {target}: {failure['status']} {failure['stderr'].strip()}")
            continue
        if parallel and target not in ("rust", "python"):
            cases.extend((target, workers, command) for workers in (0, 2))
        else:
            cases.append((target, None, command + (["--par"] if parallel else [])))
    observations = {}
    rounds = args.par_runs if parallel else args.runs
    for trial in range(rounds):
        for target, workers, cmd in (reversed(cases) if trial % 2 else cases):
            if target == "python" and trial:
                continue
            key = (target, workers)
            values = observations.setdefault(key, [])
            if values and values[-1]["status"] != "ok":
                continue
            row = sample(cmd, EXPECTED[name], workers, args.timeout)
            row.update(workload=label, target=target, trial=trial, workers=workers)
            report["samples"].append(row)
            values.append(row)
    for (target, workers), values in observations.items():
        last = values[-1]
        if last["status"] == "ok":
            times = [r["elapsed_ns"] / 1e9 for r in values]
            result = f"{statistics.median(times):.3f} s median, {min(times):.3f} s min ({len(times)} runs)"
        else:
            result = f"{last['status']}: {(last['stderr'] or last['stdout']).strip()}"
        label = target if workers is None else f"{target}, KFORTH_WORKERS={workers}"
        print(f"  {label}: {result}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--strict", action="store_true", help="return nonzero on any required failure and save JSON")
    parser.add_argument("--json", type=Path, help="write raw observations (strict default: bench-results.json)")
    parser.add_argument("--runs", type=int, default=7)
    parser.add_argument("--par", action="store_true")
    parser.add_argument("--par-runs", type=int, help="paired worker rounds (defaults to --runs)")
    parser.add_argument("--no-python", action="store_true")
    parser.add_argument("--targets", default="native", help="comma-separated kforth build targets")
    parser.add_argument("--kforth-args", default="", help="extra options for every kforth build")
    parser.add_argument("--timeout", type=float, default=600, help="seconds per execution")
    parser.add_argument("--build-timeout", type=float, default=600)
    parser.add_argument("only", nargs="*", metavar="workload")
    args = parser.parse_args()
    args.targets = args.targets.split(",")
    try:
        args.extra = shlex.split(args.kforth_args)
    except ValueError as e:
        parser.error(str(e))
    if any(flag == "--target" or flag.startswith("--target=") for flag in args.extra):
        parser.error("select build targets with --targets")
    args.par_runs = args.runs if args.par_runs is None else args.par_runs
    if not all(map(math.isfinite, (args.timeout, args.build_timeout))):
        parser.error("timeouts must be finite")
    if min(args.runs, args.par_runs, args.timeout, args.build_timeout) <= 0:
        parser.error("run counts and timeouts must be positive")
    if set(args.only) - EXPECTED.keys() or any(t in ("", "rust", "python") for t in args.targets):
        parser.error("unknown workload or invalid kforth target")
    cli = tool("KFORTH", "kforth")
    revision = invoke(["git", "rev-parse", "HEAD"], cwd=HERE, timeout=5)
    inputs = [p for folder in ("kf", "python", "rust") for p in sorted((HERE / folder).glob("*")) if p.is_file()]
    versions = {}
    for name, cmd in [("kforth", cli), ("rustc", tool("RUSTC", "rustc")), ("python", sys.executable)]:
        versions[name] = invoke([cmd, "--version"], timeout=5)["stdout"].strip() or None
    for name, executable in [("wasi", tool("WASMTIME", "wasmtime")), ("wasm", tool("NODE", "node"))]:
        if name in args.targets or (name == "wasm" and "wasm-direct" in args.targets):
            versions[name] = invoke([executable, "--version"], timeout=5)["stdout"].strip() or None
    report = dict(schema=1, revision=revision["stdout"].strip() or None, platform=platform.platform(),
                  machine=platform.machine(), versions=versions, compiler_sha256=digest(cli) if Path(cli).is_file() else None,
                  settings={k: v for k, v in vars(args).items() if k != "json"},
                  inherited_workers=os.environ.get("KFORTH_WORKERS"), inputs={str(p.relative_to(HERE)): digest(p) for p in inputs},
                  builds=[], samples=[])
    with tempfile.TemporaryDirectory(prefix="kforth-bench-") as work:
        for name in args.only or EXPECTED:
            run_group(name, False, args, Path(work), report)
        if args.par:
            run_group("mandelbrot", True, args, Path(work), report)
    report["passed"] = all(r["status"] == "ok" for r in report["builds"] + report["samples"])
    if args.json or args.strict:
        (args.json or Path("bench-results.json")).write_text(json.dumps(report, indent=2) + "\n")
    return int(args.strict and not report["passed"])


if __name__ == "__main__":
    sys.exit(main())
