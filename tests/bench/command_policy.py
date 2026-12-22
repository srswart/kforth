"""Public command boundaries. Run once per native-direct CPU, and with wasi when installed."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
CLI = Path(os.environ.get("KFORTH", ROOT / "target/debug/kforth")).resolve()
FAULT = "instruction budget exceeded"


def qualify(target, work):
    rows = []
    source = work / "case.kf"

    def build(steps, args=None):
        return subprocess.run([CLI, "build", *(args or [source]), "--target", target,
                               *([] if steps is None else ["--steps=" + str(steps)])],
                              cwd=work, text=True, capture_output=True, timeout=120)

    def check(name, body, steps, answer, *, workers=0, args=None):
        source.write_text(body)
        result = build(steps, args)
        assert result.returncode == 0, (name, result.stderr)
        artifact = Path(result.stdout.strip())
        result = subprocess.run((["wasmtime", "run"] if target == "wasi" else []) + [artifact],
                                env=dict(os.environ, KFORTH_WORKERS=str(workers)), capture_output=True,
                                text=True, cwd=work, timeout=25)
        if isinstance(answer, int):
            assert result.returncode == 0 and result.stdout == f"{answer}\n", (name, steps, result)
        else:
            assert result.returncode and not result.stdout and answer in result.stderr, (name, steps, result)
        if name == "scalar group" and steps == 4 and target.endswith("-direct"):
            site = body.rindex("+")
            assert f"byte {site}: {FAULT}" in result.stderr, result.stderr
        rows.append(dict(target=target, case=name, steps=steps, workers=workers, expected=answer,
                         exit=result.returncode, stdout=result.stdout, stderr=result.stderr))
        return artifact

    scalar = ": main ( -- i32 ) 42 ;"
    check("zero", scalar, 0, FAULT)
    good = check("one", scalar, 1, 42)
    for steps in [2**32, 2**64-1, "unlimited", None]:
        check("width", scalar, steps, 42)
    blob = good.read_bytes()
    for bad in ["", "-1", "+1", str(2**64), "4.5", "forever"]:
        assert build(bad).returncode and good.read_bytes() == blob
    for args in [["build", source, "--steps=1", "--steps=2"], ["test", source, "--steps=1"],
                 ["build", source, "--target", "wasm", "--steps=unlimited"],
                 ["build", source, "--target", "wasm-direct", "--steps=7"]]:
        assert subprocess.run([CLI, *args], cwd=work, capture_output=True).returncode
    for n, reason in [(2, FAULT), (3, "division by zero")]:
        check("first fault", ": main ( -- i32 ) 1 0 / 99 + ;", n, reason)
    for name, defs, n, value in [
        ("scalar group", ": main ( -- i32 ) 39 1 + 2 + ;", 5, 42),
        ("call", ": inc ( i32 -- i32 ) 1+ ; : main ( -- i32 ) 41 inc ;", 3, 42),
        ("if true", ": main ( -- i32 ) 1 IF 2 ELSE 3 THEN ;", 4, 2),
        ("if false", ": main ( -- i32 ) 0 IF 2 ELSE 3 THEN ;", 4, 3),
        ("empty arm", ": main ( -- i32 ) 42 1 IF ELSE 9 + THEN ;", 4, 42),
        ("until", ": main ( -- i32 ) 0 BEGIN 1+ dup 2 = UNTIL ;", 13, 2),
        ("while", ": main ( -- i32 ) 1 BEGIN dup WHILE 1- REPEAT ;", 8, 0),
    ]:
        check(name, defs, n-1, FAULT)
        check(name, defs, n, value)
    for workers in [0, 2]:
        spawn = ": inc ( i32 -- i32 ) 1+ ; : main ( -- i32 ) 41 ' inc spawn join ;"
        for n, value in [(4, FAULT),(5,42),(2**32,42),("unlimited",42)]:
            check("shared child", spawn, n, value, workers=workers)
        fixture = (ROOT / "tests/fixtures/task-work.kf").read_text().rsplit(": main", 1)[0]
        for steps in [None, 100_000]:
            check("65 starts", fixture + ": main ( -- i32 ) 65 starts ;", steps, 0, workers=workers)
            check("9 live", fixture + ": main ( -- i32 ) 1 live ;", steps, "live task limit", workers=workers)
    subprocess.run([CLI, "project", "init", "app"], cwd=work, capture_output=True, check=True)
    subprocess.run([CLI, "project", "bundle", "app", "app.kfb"], cwd=work, capture_output=True, check=True)
    for args in [["--project", "app"], ["--bundle", "app.kfb", "--lock", "app/kforth.lock"]]:
        check(args[0], scalar, 0, FAULT, args=args)
        check(args[0], scalar, 2**32, 42, args=args)
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("targets", nargs="+")
    args = parser.parse_args()
    results = []
    for target in args.targets:
        with tempfile.TemporaryDirectory() as work:
            results.extend(qualify(target, Path(work)))
    print(json.dumps(results, indent=2))
