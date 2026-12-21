"""Run the portable command inventory and its independent result/trap oracles on Apple Silicon."""
import argparse
import os
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import hosts
from exports import check_exports

from native_host import TARGET as ARM
CLI = Path(os.environ.get("KFORTH_BIN", hosts.ROOT / "target/debug/kforth")).resolve()


def run(work, sources, targets, matrix):
    cases = hosts.portable_cases()
    hosts.inventory(cases)
    try:
        hosts.inventory([row for row in cases if row[0] != "tests/fixtures/direct-records.kf"])
    except RuntimeError as error:
        assert "tests/fixtures/direct-records.kf" in str(error)
    else:
        raise AssertionError("missing fixture escaped the inventory")
    selected = [row for row in cases if not sources or Path(row[0]).stem in sources]
    if sources:
        hosts.require_exact("selection", set(sources), {Path(row[0]).stem for row in selected})
    for source, answer, calls in selected:
        for target in targets:
            result = hosts.check_host(CLI, target, work, source, answer, calls)
            print(f"PASS {target} {source} {result}", flush=True)

    if ARM in targets:
        check_exports(work, selected, not sources, matrix)
        if not sources:
            check_rejections(work)
            check_controls(work)
            check_scheduler_modes(work)
            hosts.check_assertions(CLI, work, targets)
            hosts.check_goals(CLI, work, targets)
            hosts.check_contracts(CLI, work, targets)
            if os.environ.get("KF_NATIVE_LIB_TEST"):
                subprocess.run([os.environ["KF_NATIVE_LIB_TEST"], "checker::coverage::portable_vocabulary"],check=True)
                return
            subprocess.run(["cargo", "test", "--locked", "--lib", "checker::coverage::portable_vocabulary",
                            "--", "--nocapture"], cwd=hosts.ROOT, check=True)


def check_controls(work):
    path = work / "control.kf"
    original = (hosts.ROOT / "tests/fixtures/direct-records.kf").read_text()
    cases = [(original, "2 passed, 0 failed"),
             (original.replace("ELSE ' unchanged", "ELSE ' reverse"), "expected [37], actual [73]"),
             (original.replace("Pair.* swap 10 * +", "Pair.* 10 * +"), "expected [73], actual [37]")]
    for source, marker in cases:
        path.write_text(source + "\ntest: routes T{ 1 route -> 73 }T T{ 0 route -> 37 }T ;")
        p = subprocess.run([CLI, "test", path, "--target", ARM], cwd=work, capture_output=True, text=True)
        assert p.returncode == int(source != original) and marker in p.stdout + p.stderr, p
    child = ": child ( x i32 -- i32 ) requires{ x 0> } ;"
    for action in ("join", "channel close close 0", "channel close recv swap close"):
        path.write_text(f"{child}\n: call ( i32 -- i32 ) ' child spawn {action} ;\n"
                        "test: worker T{ 0 call -> 0 }T ;")
        for workers in (0, 2):
            p = subprocess.run([CLI, "test", path, "--target", ARM], cwd=work, capture_output=True,
                               text=True, env=dict(os.environ, KFORTH_WORKERS=str(workers)))
            assert p.returncode == 1 and not p.stdout, p
            for term in ("error at `requires{`", "control.kf:2:31: note: called here", "0 passed, 1 failed"):
                assert term in p.stderr, (term, p)
    print("PASS wrong callee, swapped fields, and worker contract locations at join, close and recv")


def check_scheduler_modes(work):
    # Compile actual commands once and select the scheduler at process startup.
    for name, number in [("direct-tasks", 500), ("direct-channels", 221714), ("task-failure", None)]:
        src = hosts.ROOT / f"tests/fixtures/{name}.kf"
        for target in ("native", ARM):
            exe = subprocess.check_output([CLI, "build", src, "--target", target], cwd=work, text=True).strip()
            for permits in (0, 2):
                p = subprocess.run([exe], env=dict(os.environ, KFORTH_WORKERS=str(permits)),
                                   capture_output=True, timeout=15)
                if number is None:
                    assert p.returncode and not p.stdout and b"division by zero" in p.stderr, p
                else:
                    assert (p.returncode, p.stdout, p.stderr) == (0, f"{number}\n".encode(), b""), p
    print("PASS Rust and ARM commands at 0 and 2 permits, including worker failure")


def check_rejections(work):
    cases = hosts.INVENTORY["rejected"]
    for name, reason in cases.items():
        path = hosts.ROOT / f"tests/fixtures/{name}.kf"
        p = subprocess.run([CLI, "build", path, "--target", ARM], cwd=work, capture_output=True)
        assert p.returncode == 1 and not p.stdout and p.stderr.startswith(f"{path}:{reason}".encode()), p
    path = hosts.ROOT / hosts.INVENTORY["interactive"]
    p = subprocess.run([CLI, "build", path, "--target", ARM], cwd=work, capture_output=True)
    assert p.returncode == 1 and not p.stdout and b"interactive browser session" in p.stderr, p
    print(f"PASS ARM {len(cases)} checker rejections and the UI host exclusion", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sources", nargs="*")
    parser.add_argument("--target", action="append", choices=[ARM, "native", *hosts.BROWSERS])
    parser.add_argument("--write-matrix", type=Path, help="write the full observed vocabulary table")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        run(Path(temp).resolve(), args.sources, args.target or [ARM, "native", *hosts.BROWSERS], args.write_matrix)
