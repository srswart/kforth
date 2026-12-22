#!/usr/bin/env python3
"""Measure matched command policies and worker counts on one host."""
import argparse
from argparse import Namespace
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile

import run as bench


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--targets", required=True, help="comma-separated command targets")
    parser.add_argument("--opt", choices=["0", "1"], help="direct command optimization level")
    parser.add_argument("--rounds", default=3, type=int)
    parser.add_argument("--timeout", default=180, type=float)
    parser.add_argument("--json", required=True, type=Path)
    args = parser.parse_args()
    if args.rounds < 2 or not 0 < args.timeout < float("inf"):
        parser.error("use at least two rounds and a finite positive timeout")
    cli = bench.tool("KFORTH", "kforth")
    report = dict(revision=subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=bench.HERE, text=True).strip(),
                  platform=platform.platform(), cpu_count=os.cpu_count(), compiler_sha256=bench.digest(cli),
                  rustc=subprocess.check_output(["rustc", "-V"], text=True).strip(),
                  optimization=args.opt, warmup_rounds=1, rounds=args.rounds, timeout=args.timeout, builds=[], samples=[])
    passed = True
    with tempfile.TemporaryDirectory() as tmp:
        for target in args.targets.split(","):
            cases = []
            for program, policy in [("mandelbrot", "unlimited"), ("mandelbrot-par", "unlimited"),
                                    ("mandelbrot-par", "10000000000")]:
                work = Path(tmp) / target / program / policy
                work.mkdir(parents=True)
                cmd = bench.build(program, target, work, Namespace(extra=["--steps="+policy] + (["--opt="+args.opt] if args.opt else []), build_timeout=600), report)
                build = report["builds"][-1]
                build["policy"] = policy
                if not cmd:
                    passed = False
                    continue
                for workers in ([0, 2] if program.endswith("-par") and target != "wasi" else [0]):
                    cases.append((cmd, program, policy, workers, build["artifact_sha256"]))
            for trial in range(-1, args.rounds):
                for cmd, program, policy, workers, artifact in (reversed(cases) if trial % 2 else cases):
                    row = bench.sample(cmd, bench.EXPECTED["mandelbrot"], workers, args.timeout)
                    row.update(target=target, program=program, policy=policy, workers=workers,
                               trial=trial, artifact_sha256=artifact)
                    report["samples"].append(row)
                    passed &= row["status"] == "ok"
                    print(target, program, policy, workers, trial, row["status"], round(row["elapsed_ns"]/1e9, 3), flush=True)
                    args.json.write_text(json.dumps(report, indent=2)+"\n")
    report["passed"] = passed
    args.json.write_text(json.dumps(report, indent=2)+"\n")
    return int(not passed)


if __name__ == "__main__":
    raise SystemExit(main())
