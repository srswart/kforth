#!/usr/bin/env python3
"""Build and time the kforth, Rust and Python versions of each benchmark.

    python3 bench/run.py                 # sequential suite
    python3 bench/run.py --par           # add the two-worker Mandelbrot comparison
    python3 bench/run.py --no-python     # skip the slow CPython runs
    python3 bench/run.py --targets native,arm64-macos-direct
    python3 bench/run.py --kforth-args="--contracts=off"   # passed to every kforth build

Set KFORTH to pick a compiler other than the `kforth` on PATH. Every program
prints one checksum; a run only counts when it matches EXPECTED.
"""
import argparse
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
EXPECTED = {"mandelbrot": 96849353, "gcdsum": 84622840, "xorshift": -10284706, "sieve": 2354940}
PAR_TIMEOUT = 600


def build_kforth(name, work, target, extra=()):
    """Return the command for the built program, or a string describing the build failure."""
    kforth = os.environ.get("KFORTH", "kforth")
    out = subprocess.run(
        [kforth, "build", str(HERE / "kf" / f"{name}.kf"), "--target", target, *extra],
        cwd=work,
        capture_output=True,
        text=True,
    )
    if out.returncode:
        lines = (out.stdout + out.stderr).strip().splitlines()
        return "build failed: " + (lines[0] if lines else "no diagnostic")
    return [out.stdout.strip().splitlines()[-1]]


def build_rust(name, work):
    """Return the command for the built program, or a string describing the build failure."""
    exe = Path(work) / f"rust-{name}"
    try:
        subprocess.run(
            ["rustc", "-C", "opt-level=3", "-o", str(exe), str(HERE / "rust" / f"{name}.rs")],
            check=True,
        )
    except (OSError, subprocess.CalledProcessError) as error:
        return f"build failed: {error}"
    return [str(exe)]


def measure(cmd, expected, runs, env=None, timeout=None):
    if isinstance(cmd, str):
        return cmd
    times = []
    for _ in range(runs):
        start = time.perf_counter()
        try:
            out = subprocess.run(
                cmd, capture_output=True, text=True, timeout=timeout, env={**os.environ, **(env or {})}
            )
        except subprocess.TimeoutExpired:
            return f"no result after {timeout} s"
        elapsed = time.perf_counter() - start
        if out.returncode:
            lines = out.stderr.strip().splitlines()
            reason = next((l for l in lines if "program failed" in l), lines[-1] if lines else "")
            return "failed: " + reason.strip()
        if int(out.stdout.strip()) != expected:
            return f"wrong checksum {out.stdout.strip()}"
        times.append(elapsed)
    return f"{statistics.median(times):8.3f} s median, {min(times):8.3f} s min ({runs} runs)"


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--runs", type=int, default=7, help="timed runs per compiled program")
    parser.add_argument("--par", action="store_true", help="also time the two-worker Mandelbrot")
    parser.add_argument("--no-python", action="store_true", help="skip CPython")
    parser.add_argument(
        "--targets",
        default="native",
        help="comma-separated kforth targets, e.g. native,arm64-macos-direct",
    )
    parser.add_argument(
        "--kforth-args",
        default="",
        help='extra arguments for every kforth build, e.g. "--contracts=off"',
    )
    parser.add_argument("only", nargs="*", help="benchmark names (default: all)")
    args = parser.parse_args()
    python = None if args.no_python else [sys.executable]
    targets = args.targets.split(",")
    extra = args.kforth_args.split()

    work = tempfile.mkdtemp(prefix="kforth-bench-")
    try:
        for name in args.only or EXPECTED:
            expected = EXPECTED[name]
            print(f"\n{name}")
            for target in targets:
                result = measure(build_kforth(name, work, target, extra), expected, args.runs)
                print(f"  kforth {target:<19}", result)
            print(f"  {'rust':<26}", measure(build_rust(name, work), expected, args.runs))
            if python:
                print(f"  {'python':<26}", measure(python + [str(HERE / "python" / f"{name}.py")], expected, 1))
        if args.par:
            expected = EXPECTED["mandelbrot"]
            print("\nmandelbrot, two workers")
            for target in targets:
                exe = build_kforth("mandelbrot-par", work, target, extra)
                for workers in ("0", "2"):
                    result = measure(exe, expected, 1, {"KFORTH_WORKERS": workers}, PAR_TIMEOUT)
                    print(f"  kforth {target}, KFORTH_WORKERS={workers}:", result)
            rust = build_rust("mandelbrot", work)
            rust = rust if isinstance(rust, str) else rust + ["--par"]
            print(f"  {'rust':<26}", measure(rust, expected, args.runs))
            if python:
                script = str(HERE / "python" / "mandelbrot.py")
                print(f"  {'python':<26}", measure(python + [script, "--par"], expected, 1))
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
