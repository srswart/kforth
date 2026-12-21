"""Run the owned export acceptance cases against an installed or freshly built CLI."""
from pathlib import Path
import argparse
import json
import shutil
import subprocess
import tempfile

fixtures = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("cli", nargs="?", default="kforth")
parser.add_argument("--bowling-project", type=Path, help="checkout of the downstream scorer")
args = parser.parse_args()
cli = Path(shutil.which(args.cli)).resolve()
with tempfile.TemporaryDirectory() as scratch:
    def run(*args):
        return subprocess.check_output(args, text=True, cwd=scratch).strip()

    def component(core, wit):
        run("wasm-tools", "component", "embed", wit, core, "-o", "embedded.wasm")
        run("wasm-tools", "component", "new", "embedded.wasm", "-o", "component.wasm")
        run("wasm-tools", "validate", "component.wasm")

    source = Path(scratch, "owned.kf")
    shutil.copyfile(fixtures / "owned.kf", source)
    assert "3 passed, 0 failed" in run(cli, "test", source)
    if args.bowling_project:
        project = args.bowling_project.resolve()
        scorer = Path(scratch, "bowling")
        (scorer / "src/scorer").mkdir(parents=True)
        for name in ["kforth.project", "kforth.lock", "src/scorer/main.kf"]:
            shutil.copyfile(project / name, scorer / name)

    for target in ["wasm", "wasm-direct"]:
        core = run(cli, "build", source, "--target", target)
        run("node", fixtures / "core.cjs", core)
        for world, invocation, expected in [
            ("bytes", "reverse-bytes([195, 169])", "[169, 195]"),
            ("text", 'echo-text("é")', '"é"'),
        ]:
            component(core, fixtures / f"{world}.wit")
            actual = run("wasmtime", "run", "--invoke", invocation, "component.wasm")
            assert actual == expected, (invocation, actual)
            print(target, invocation, actual)

        if args.bowling_project:
            core = run(cli, "build", "--project", scorer, "--target", target)
            run("node", fixtures / "bowling.cjs", core)
            component(core, project / "wit/scorer.wit")
            request = list(b'{"rolls":[7,4]}')
            reply = run("wasmtime", "run", "--invoke", f"handle({request})", "component.wasm")
            assert bytes(json.loads(reply)) == b'{"error":"too_many_pins","roll":1}'
            print(target, "bowling core 200/422/200 and WIT handle passed")
