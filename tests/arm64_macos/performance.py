"""Freeze, verify, then measure the same public commands with an installed release compiler."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import tempfile
import time

from delivery import ARM, ROOT, digest, VERIFY, MANIFEST
from native_host import LINUX

TARGETS = ["native", ARM]
GAME = '{"rolls":[10,7,3,9,0,10,0,8,8,2,0,6,10,10,10,8,1]}'
REPLY = b'{"score":167,"complete":true}'
# Counts stay inside the independent buffer work budget per invocation.
COUNTS = {"arithmetic": 2_000_000, "resource": 100_000, "bowling": 64}
TIMED_BATCHES = {"arithmetic": 4, "resource": 32, "bowling": 128}
BUILD_REPEATS = 5
RUN_REPEATS = 11
SOURCE_SHA = "e45185341fbb107d408d515c489f8270d8f2a70aafbe4e58e0767dd51baf4daf"


def output(args, cwd=None, env=None):
    return subprocess.check_output(args, cwd=cwd, env=env, text=True, timeout=60).strip()


def workloads(project):
    scorer = project / "src/scorer/main.kf"
    if digest(scorer) != SOURCE_SHA:
        raise ValueError("scorer has changed; review and freeze the new inputs before comparing")
    source, tail = scorer.read_text().split(": main ( -- i32 ) status ;")
    assert "test:" in tail and source.count("export : handle ( Buffer -- Buffer )") == 1
    # Both command targets call the original handler privately from the same loop.
    source = source.replace("export : handle", ": handle").replace("export : status", ": status")
    check_bytes = "\n".join(f" & {i} b@ {byte} = r> and >r" for i, byte in enumerate(REPLY))
    source += (f'\n: kernel ( i32 -- i32 ) r#"{GAME}"# string & utf8-bytes nip handle\n'
               f' & len {len(REPLY)} = >r\n{check_bytes}\n'
               ' drop status 200 = r> and 1 and + ;\n')
    return {"bowling": source,
            "arithmetic": ": kernel ( i32 -- i32 ) dup 13 lshift xor dup 17 rshift xor dup 5 lshift xor ;\n",
            "resource": ": kernel ( i32 -- i32 ) 255 and >r 1 buffer &mut 0 r> b! & 0 b@ nip 37 + ;\n"}


def expected(name, count):
    if name == "bowling":
        return count
    if name == "resource":
        return ((1 + (count - 1) * 37) & 255) + 37 if count else 1
    x = 1
    for _ in range(count):
        x ^= (x << 13) & 0xffffffff
        x ^= x >> 17
        x ^= (x << 5) & 0xffffffff
    return x if x < 2**31 else x - 2**32


def checked(argv, cwd, env):
    start = time.perf_counter_ns()
    p = subprocess.run(argv, cwd=cwd, env=env, capture_output=True, timeout=90)
    elapsed = time.perf_counter_ns() - start
    if p.returncode or p.stderr:
        raise RuntimeError(f"{argv}: {p.returncode} {p.stderr.decode(errors='replace')}")
    return p.stdout, elapsed


def verify(data, answer):
    if data != f"{answer}\n".encode():
        raise ValueError(f"timing invalid: expected {answer}, got {data!r}")


def timed_entries(work, sources, env):
    raw = output(["cargo", "test", "--locked", "--bin", "kforth", "--no-run",
                  "--message-format=json"], ROOT, env)
    runner, = [e["executable"] for e in map(json.loads, raw.splitlines())
               if e.get("target", {}).get("name") == "kforth" and e.get("executable")]
    hosts = {}
    for name in COUNTS:
        folder = work / f"throughput-{name}"
        folder.mkdir()
        (folder / "batch.kf").write_bytes(sources[name, 1].read_bytes())
        subprocess.run([runner, "--ignored", "--exact", f"driver::build::{'linux_direct' if LINUX else 'arm64_macos'}::publication::time_command_entries"],
                       env=dict(env, KF_PERF_WORK=str(folder)), cwd=ROOT, check=True, capture_output=True)
        raw = output(["cargo", "build", "--release", "--frozen", "--target", "host-tuple",
                      "--target-dir", folder / "target", "--message-format=json"], folder, env)
        exe, = [e["executable"] for e in map(json.loads, raw.splitlines()) if e.get("executable")]
        hosts[name, "native"] = Path(exe)
        hosts[name, ARM] = folder / "arm/program"
    return hosts


def timed_batch(exe, name, answer, work, env):
    count = TIMED_BATCHES[name]
    p = subprocess.run([exe, str(count)], cwd=work, env=env, capture_output=True, check=True, timeout=90)
    if p.stdout != f"{answer}\n".encode() * (count + 1):
        raise ValueError("wrong batch output; discarded timing")
    elapsed = int(p.stderr)
    assert elapsed > 0
    return elapsed


def measure(kit, project, save):
    if ARM is None:
        raise RuntimeError("requires a supported native-direct host")
    env = dict(os.environ, CARGO_NET_OFFLINE="true", KFORTH_WORKERS="0")
    # Generated native packages must use the per-build target, including their intermediate files.
    env.pop("CARGO_BUILD_BUILD_DIR", None)
    env.pop("RUSTC_WRAPPER", None)
    env.pop("RUSTC_WORKSPACE_WRAPPER", None)
    kernels = workloads(project)
    save.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp).resolve()
        subprocess.run([os.sys.executable, kit / "install.py", VERIFY, "--prefix", work / "install"],
                       check=True, cwd=work, env=env, capture_output=True)
        cli = work / "install/bin/kforth"
        sources, answers, binaries = {}, {}, {}
        for name, kernel in kernels.items():
            for units in (0, 1, 2):
                count = COUNTS[name] * units
                src = work / f"{name}-{units}.kf"
                start = 0 if name == "bowling" else 1
                src.write_text(kernel + f": main ( -- i32 ) {start} {count} >r "
                               "begin r@ 0> while kernel r> 1- >r repeat r> drop ;\n")
                sources[name, units] = src
                answers[name, units] = expected(name, count)
        plan = dict(revision=output(["git", "rev-parse", "HEAD"], ROOT),
                    scorer_revision=output(["git", "rev-parse", "HEAD"], project),
                    scorer_sha256=SOURCE_SHA,
                    os=platform.freedesktop_os_release()["PRETTY_NAME"] if LINUX else platform.mac_ver()[0],
                    hardware=(os.environ.get("KF_PERF_HARDWARE") or output(["lscpu"])) if LINUX else output(["sysctl","-n","machdep.cpu.brand_string"]),
                    rustc=output(["rustc", "--version"]), architecture=platform.machine(),
                    kitspec=json.loads((kit / MANIFEST).read_text()),
                    installed_bytes=cli.stat().st_size, kit_bytes=sum(p.stat().st_size for p in kit.rglob("*") if p.is_file()),
                    build_repetitions=BUILD_REPEATS, run_repetitions=RUN_REPEATS, workers=0,
                    builds="cold: new output and Cargo target per sample; warm: immediate identical rebuild; OS/tool caches warm",
                    startup="launch to validated stdout and exit for a zero-iteration command",
                    throughput="monotonic wall time inside one process, after one warmup, including fresh command context and result flush per batch",
                    batches_per_sample=TIMED_BATCHES,
                    memory="maximum resident bytes from a separate Darwin time -l run of 2N",
                    workloads={name:dict(batch=COUNTS[name], source_hashes=[digest(sources[name,i]) for i in (0,1,2)],
                                         expected=[answers[name,i] for i in (0,1,2)]) for name in kernels})
        if LINUX:
            plan.update(kernel=platform.release(), libc=platform.libc_ver(), cpu=output(["lscpu"]),
                        cc=output(["cc","--version"]).splitlines()[0], linker=output(["ld","--version"]).splitlines()[0],
                        memory="GNU time %M for 2N, KiB multiplied by 1024")
        else:
            plan["sdk"] = output(["xcrun","--sdk","macosx","--show-sdk-version"])
        (save / "plan.json").write_text(json.dumps(plan, indent=2) + "\n")

        def build(name, units, target, folder):
            raw, elapsed = checked([cli, "build", sources[name, units], "--target", target], folder, env)
            exe = Path(raw.decode().strip())
            if not exe.is_absolute() or not exe.resolve().is_relative_to(folder / "target"):
                raise ValueError("invalid build result")
            return exe, elapsed

        def run(name, units, exe):
            data, elapsed = checked([exe], work, env)
            verify(data, answers[name, units])
            return elapsed

        # Validate every measured source shape first; never accept timings for incorrect programs.
        for name in kernels:
            for target in TARGETS:
                for units in (0, 1, 2):
                    exe, _ = build(name, units, target, work)
                    run(name, units, exe)
                    binaries[name, target, units] = exe
        try:
            verify(b"0\n", 1)
        except ValueError:
            pass
        else:
            raise AssertionError("changed output accepted")

        steady = timed_entries(work, sources, env)
        for (name, target), exe in steady.items():
            timed_batch(exe, name, answers[name, 1], work, env)
        rows = []
        for name in kernels:
            for trial in range(BUILD_REPEATS):
                for target in (TARGETS if trial % 2 == 0 else TARGETS[::-1]):
                    with tempfile.TemporaryDirectory(dir=work) as fresh:
                        folder = Path(fresh)
                        for kind in ("cold_build_ns", "warm_build_ns"):
                            exe, elapsed = build(name, 1, target, folder)
                            run(name, 1, exe)
                            rows.append([name, target, kind, trial, elapsed])
            for trial in range(RUN_REPEATS):
                for target in (TARGETS if trial % 2 == 0 else TARGETS[::-1]):
                    times = {}
                    for units in ((0, 1, 2) if trial % 2 == 0 else (2, 1, 0)):
                        times[units] = run(name, units, binaries[name, target, units])
                        rows.append([name, target, ["startup_ns", "batch_ns", "double_batch_ns"][units], trial, times[units]])
                    elapsed = timed_batch(steady[name, target], name, answers[name, 1], work, env)
                    rows.append([name, target, "steady_ns", trial, elapsed])
            for target in TARGETS:
                exe = binaries[name, target, 2]
                rows.append([name, target, "executable_bytes", 0, exe.stat().st_size])
                for trial in range(5):
                    p = subprocess.run(["/usr/bin/time", *(["-f","rss=%M"] if LINUX else ["-l"]), exe], cwd=work, env=env,
                                       capture_output=True, check=True, timeout=90)
                    verify(p.stdout, answers[name, 2])
                    rss = re.search(rb"^rss=(\d+)$" if LINUX else rb"^\s*(\d+)\s+maximum resident set size$", p.stderr, re.M)
                    if not rss:
                        raise ValueError("missing peak resident measurement")
                    rows.append([name, target, "peak_rss_bytes", trial, int(rss[1]) * (1024 if LINUX else 1)])
            print("measured", name, flush=True)
        lines = ",\n".join("    " + json.dumps(row) for row in rows)
        (save / "samples.json").write_text(
            '{"columns": ["workload", "target", "metric", "trial", "value"],\n'
            ' "rows": [\n' + lines + '\n ]}\n')


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("kit", "project", "output"):
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    measure(args.kit.resolve(), args.project.resolve(), args.output.resolve())
