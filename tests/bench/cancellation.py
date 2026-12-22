"""Verify sibling failure can unwind real poll-only commands. Always bound mutant lifetime."""
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
RUNTIME = ROOT / "src/backend/arm64_macos"


def check():
    target = {("Darwin", "arm64"): "arm64-macos-direct",
              ("Linux", "aarch64"): "arm64-linux-direct",
              ("Linux", "x86_64"): "x86_64-linux-direct"}[platform.system(), platform.machine()]
    results = []
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        subprocess.run(["cargo", "test", "--locked", "--lib", "backend::cancellation::write_poll_only_commands",
                        "--", "--exact", "--ignored"], env=dict(os.environ, KF_CANCEL_TEST_DIR=temp),
                       cwd=ROOT, check=True, stdout=sys.stderr)
        for variant in ("good", "mutant"):
            for backend in ("native", target):
                exe = work / (backend + "-" + variant)
                if backend == "native":
                    cmd = ["rustc", "--edition=2024", "-O", work / (variant + ".rs"), "-o", exe]
                else:
                    cmd = ["/usr/bin/cc", "-std=c11", RUNTIME / "command.c", RUNTIME / "context.c",
                           work / f"{target}-{variant}.s", work / "runtime.a", "-o", exe]
                    if platform.system() == "Linux":
                        cmd.extend(["-pthread", "-ldl", "-lm", "-Wl,-z,noexecstack"])
                subprocess.run(cmd, cwd=work, check=True)
                try:
                    r = subprocess.run([exe], cwd=work, env=dict(os.environ, KFORTH_WORKERS="2"),
                                       timeout=2 if variant == "mutant" else 10, capture_output=True)
                except subprocess.TimeoutExpired:
                    if variant != "mutant":
                        raise
                    results.append(dict(backend=backend, variant=variant, verdict="timeout"))
                else:
                    assert variant == "good" and r.returncode == 101 and not r.stdout, (exe, r)
                    assert b"division by zero" in r.stderr and b"budget exceeded" not in r.stderr, r.stderr
                    results.append(dict(backend=backend, variant=variant, exit=r.returncode,
                                        verdict="sibling diagnostic retained", stderr=r.stderr.decode()))
    return results


if __name__ == "__main__":
    print(json.dumps(check(), indent=2))
