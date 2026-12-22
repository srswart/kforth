"""Qualify the checked bowling handler against both Wasm targets on the same byte corpus."""
import argparse
import hashlib
import json
import time
import os
from pathlib import Path
import struct
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
CLI = Path(os.getenv("KFORTH_BIN",ROOT / "target/debug/kforth")).resolve()
from native_host import LINUX, TARGET as ARM, lib_test
ZERO = b'{"rolls":[0,0]}'
GAME = b'{"rolls":[10,7,3,9,0,10,0,8,8,2,0,6,10,10,10,8,1]}'
SCORE = b'{"score":0,"complete":false}'
BAD = b'{"error":"bad_request"}'
CASES = [
    ("full game", GAME, 200, b'{"score":167,"complete":true}'),
    ("rejected roll", b'{"rolls":[7,4]}', 422, b'{"error":"too_many_pins","roll":1}'),
    ("valid after rejection", ZERO, 200, SCORE),
    ("malformed", b'{', 400, BAD),
    ("1703 spaces", ZERO + b' ' * 1703, 200, SCORE),
    ("1704 spaces", ZERO + b' ' * 1704, 200, SCORE),
    ("mixed JSON whitespace", b' \t\r\n' + ZERO + b'\n\t ', 200, SCORE),
    ("form feed", ZERO + b'\x0c', 400, BAD),
    ("invalid UTF-8", b'\xff', 400, BAD),
    ("full MiB", ZERO.ljust(1 << 20, b' '), 200, SCORE),
    ("valid after full MiB", ZERO, 200, SCORE),
]


def run(*args, **kwargs):
    return subprocess.check_output(args, timeout=180, **kwargs)


def verify(target, data):
    pos = 0
    for name, _, want_status, want_reply in CASES:
        if pos + 8 > len(data):
            raise ValueError(f"{target}: missing frame for {name}")
        status, size = struct.unpack_from("<II", data, pos)
        pos += 8
        reply = data[pos:pos+size]
        if (status, reply, len(reply)) != (want_status, want_reply, size):
            raise ValueError(f"{target}: {name}: {(status, reply)!r}")
        pos += size
    if pos != len(data):
        raise ValueError(f"{target}: extra reply bytes")


def main(project, timings=None):
    for name, directory in [("compiler", ROOT), ("consumer", project)]:
        revision = run("git", "rev-parse", "HEAD", cwd=directory).decode().strip()
        print(f"{name} revision {revision}")
    source = project / "src/scorer/main.kf"
    source_id = hashlib.sha256(source.read_bytes()).hexdigest()
    assert source_id == "e45185341fbb107d408d515c489f8270d8f2a70aafbe4e58e0767dd51baf4daf", source_id
    print("scorer source sha256", source_id)
    with tempfile.TemporaryDirectory() as tmp:
        d = Path(tmp)
        paths = []
        for i, (_, body, _, _) in enumerate(CASES):
            path = d / f"body-{i}"
            path.write_bytes(body)
            paths.append(path)
        reports = [run(CLI, "test", "--project", project, "--seed", "42", "--target", target, cwd=d)
                   for target in ("native", ARM)]
        if reports[0] != reports[1] or b"129 passed, 0 failed" not in reports[0]:
            raise ValueError(f"scorer body gate: {reports!r}")
        print(reports[1].decode().strip())
        adapter = d / "scorer"
        run(*lib_test("backend::arm64_macos::adapter::build_checked_scorer"), cwd=ROOT,
            env={**os.environ, "KF_SCORER_PROJECT": str(project), "KF_SCORER_OUTPUT": str(adapter)})
        commands = {ARM: [adapter, *paths]}
        oversize = d / "oversize"
        oversize.write_bytes(bytes((1 << 20) + 1))
        refused = subprocess.run([adapter, oversize], capture_output=True, timeout=10)
        if refused.returncode != 2 or refused.stdout:
            raise ValueError("adapter did not refuse oversized input before publishing")
        for target in (() if LINUX else ("wasm", "wasm-direct")):
            core = run(CLI, "build", "--project", project, "--contracts=off", "--target", target, cwd=d).decode().strip()
            commands[target] = ["node", ROOT / "tests/components/bowling.cjs", core, "--files", *paths]
        observations = {}
        samples = []
        for trial in range(3 if timings else 1):
            for target, command in commands.items():
                start = time.perf_counter_ns()
                data = run(*command)
                elapsed = time.perf_counter_ns() - start
                verify(target, data)
                observations[target] = data
                digest = hashlib.sha256(data).hexdigest()
                samples.append(dict(target=target, trial=trial, elapsed_ns=elapsed, frames=len(CASES), sha256=digest))
                if not trial:
                    print(f"{target}: {len(CASES)} exact frames, sha256 {digest}")
        if timings:
            timings.write_text(json.dumps(dict(source_sha256=source_id, level=os.getenv("KF_TEST_OPT", "0"),
                                               samples=samples), indent=2) + "\n")
        # Keep status fixed and flip one byte of a correct reply.
        wrong = bytearray(observations[ARM])
        wrong[8] ^= 1
        try:
            verify("mutant", wrong)
        except ValueError:
            print("changed reply byte rejected")
        else:
            raise AssertionError("missed wrong bytes at the right status")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project", type=Path)
    parser.add_argument("--timings", type=Path)
    args = parser.parse_args()
    main(args.project.resolve(), args.timings)
