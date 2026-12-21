"""Run the owned export acceptance cases against an installed or freshly built CLI."""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

fixtures = Path(__file__).resolve().parent
cli = Path(shutil.which(sys.argv[1] if len(sys.argv) > 1 else "kforth")).resolve()
with tempfile.TemporaryDirectory() as scratch:
    def run(*args):
        return subprocess.check_output(args, text=True, cwd=scratch).strip()

    source = Path(scratch, "owned.kf")
    shutil.copyfile(fixtures / "owned.kf", source)
    assert "3 passed, 0 failed" in run(cli, "test", source)
    core = run(cli, "build", source, "--target", "wasm")
    run("node", fixtures / "core.cjs", core)
    for world, invocation, expected in [
        ("bytes", "reverse-bytes([195, 169])", "[169, 195]"),
        ("text", 'echo-text("é")', '"é"'),
    ]:
        run("wasm-tools", "component", "embed", fixtures / f"{world}.wit", core, "-o", "embedded.wasm")
        run("wasm-tools", "component", "new", "embedded.wasm", "-o", "component.wasm")
        run("wasm-tools", "validate", "component.wasm")
        actual = run("wasmtime", "run", "--invoke", invocation, "component.wasm")
        assert actual == expected, (invocation, actual)
        print(invocation, actual)
