#!/usr/bin/env python3
"""Interleave direct optimization levels and the corresponding Rust-backed target."""
import argparse
import json
import os
from pathlib import Path
import platform
import statistics
import sys
import tempfile

import run


def measure(args, work, report):
    reference = "wasm" if args.direct == "wasm-direct" else "native"
    for name, expected in run.EXPECTED.items():
        cases = {}
        for label, target, flags in [("zero", args.direct, ["--opt=0"]), ("one", args.direct, ["--opt=1"]),
                                     ("reference", reference, [])]:
            args.extra = flags
            for build_kind in ("clean", "warm"):
                command = run.build(name, target, work, args, report)
                row = report["builds"][-1]
                row.update(level=label, build_kind=build_kind)
                if command is None:
                    break
                row["artifact_bytes"] = Path(command[-1]).stat().st_size
            if command:
                cases[label] = command
        if args.release_gate:
            for label, command in cases.items():
                rss_file = work / "rss-bytes"
                rss = run.sample([sys.executable, run.HERE / "peak_rss.py", rss_file, *command],
                                 expected, None, args.timeout)
                if rss["status"] == "ok":
                    rss["peak_bytes"] = int(rss_file.read_text())
                rss.update(workload=name, level=label)
                report["rss"].append(rss)
        hashes = {r["level"]: r["artifact_sha256"] for r in report["builds"]
                  if r["workload"] == name and r["status"] == "ok"}
        times = {label: [] for label in cases}
        for trial in range(args.rounds):
            order = list(cases)
            offset = trial % len(order) if order else 0
            for label in order[offset:] + order[:offset]:
                row = run.sample(cases[label], expected, None, args.timeout)
                row.update(level=label, workload=name, trial=trial, artifact_sha256=hashes[label])
                report["samples"].append(row)
                if row["status"] == "ok":
                    times[label].append(row["elapsed_ns"])
        medians = {k: statistics.median(v) for k,v in times.items() if len(v) == args.rounds}
        ratio = medians["one"] / medians["reference"] if {"one","reference"} <= medians.keys() else None
        paired = [one / ref for one, ref in zip(times["one"], times["reference"])] if ratio is not None else []
        report["kernels"][name] = dict(median_ns=medians, ratio=ratio, paired_ratios=paired)
        print(name, report["kernels"][name], flush=True)
    negative = run.sample([sys.executable, "-c", "print(0)"], 1, None, args.timeout)
    report["negative"] = negative
    correct = negative["status"] == "wrong_checksum" and all(
        row["status"] == "ok" for row in report["builds"] + report["samples"] + report.get("rss", []))
    report["correct"] = correct and len(report["samples"]) == len(run.EXPECTED) * 3 * args.rounds
    report["gate"] = ("unqualified-emulation" if args.emulated else
                      "observational" if reference == "wasm" else
                      "pass" if report["correct"] and all(k["ratio"] <= report["threshold"] for k in report["kernels"].values())
                      else "miss")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("direct", choices=["wasm-direct","arm64-macos-direct","arm64-linux-direct","x86_64-linux-direct"])
    p.add_argument("--json", required=True, type=Path)
    p.add_argument("--rounds", type=int, default=3)
    p.add_argument("--release-gate", action="store_true", help="apply the 2.5x native ceiling and collect per-artifact peak RSS")
    p.add_argument("--emulated", action="store_true")
    args = p.parse_args()
    if args.rounds < 1:
        p.error("rounds must be positive")
    args.timeout = args.build_timeout = 600
    cli = run.tool("KFORTH","kforth")
    report = dict(direct=args.direct, platform=platform.platform(), machine=platform.machine(),
                  compiler_sha256=run.digest(cli), cpu_count=os.cpu_count(),
                  revision=run.invoke(["git","rev-parse","HEAD"],timeout=10,cwd=run.HERE)["stdout"].strip(),
                  rustc=run.invoke([run.tool("RUSTC","rustc"),"-Vv"],timeout=10)["stdout"],
                  node=run.invoke(["node","--version"],timeout=10)["stdout"].strip() if args.direct=="wasm-direct" else None,
                  workers=os.environ.get("KFORTH_WORKERS"), builds=[], samples=[], kernels={})
    report["threshold"] = 2.5 if args.release_gate else 5
    if args.release_gate:
        report["rss"] = []
    with tempfile.TemporaryDirectory(prefix="kforth-opt-") as tmp:
        measure(args, Path(tmp), report)
    args.json.write_text(json.dumps(report,indent=2)+"\n")
    return int(not report["correct"] or report["gate"]=="miss")


if __name__ == "__main__":
    sys.exit(main())
