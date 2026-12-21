"""Run the portable command inventory and its independent result/trap oracles on Apple Silicon."""
import argparse
import os
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import hosts

ARM = "arm64-macos-direct"
CLI = Path(os.environ.get("KFORTH_BIN", hosts.ROOT / "target/debug/kforth")).resolve()


def run(work, sources, targets):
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


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sources", nargs="*")
    parser.add_argument("--target", action="append", choices=[ARM, "native", *hosts.BROWSERS])
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        run(Path(temp).resolve(), args.sources, args.target or [ARM, "native", *hosts.BROWSERS])
