"""Build and execute a doubling call tree at both native levels in fresh directories."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]


def measure(target, directory):
    compiler = Path(os.environ.get("KFORTH", ROOT / "target/release/kforth")).resolve()
    rows = []
    for depth in (12, 16, 20):
        words = [": w0 ( i32 -- i32 ) 1+ ;"]
        for i in range(1, depth + 1):
            words.append(f": w{i} ( i32 -- i32 ) w{i-1} w{i-1} ;")
        words.append(f": main ( -- i32 ) 0 w{depth} ;")
        for level in (0, 1):
            work = directory / f"{depth}-{level}"
            work.mkdir()
            source = work / "tree.kf"
            source.write_text("\n".join(words) + "\n")
            start = time.monotonic_ns()
            path = subprocess.check_output(
                [compiler, "build", source, "--target", target, f"--opt={level}"],
                cwd=work, text=True, timeout=120).strip()
            build_ns = time.monotonic_ns() - start
            exe = work / path
            result = subprocess.run([exe], capture_output=True, text=True, timeout=120, check=True)
            assert (result.stdout, result.stderr) == (f"{1 << depth}\n", ""), result
            rows.append(dict(depth=depth, level=level, bytes=exe.stat().st_size,
                             build_ns=build_ns, result=1 << depth))
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target")
    parser.add_argument("--json", required=True, type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        rows = measure(args.target, Path(tmp))
    args.json.write_text(json.dumps(dict(target=args.target, samples=rows), indent=2) + "\n")
