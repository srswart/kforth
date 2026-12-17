"""Build the self-contained playground under target/playground."""
import json
from pathlib import Path
import shutil
import subprocess

WEB = Path(__file__).resolve().parent
OUT = WEB.parent / "target" / "playground"


def build():
    messages = subprocess.check_output([
        "cargo", "build", "--locked", "--release", "--example", "kforth_web",
        "--target", "wasm32-unknown-unknown", "--message-format=json-render-diagnostics",
    ], cwd=WEB.parent, text=True)
    results = (json.loads(line) for line in messages.splitlines())
    module, = [Path(name) for result in results if result.get("target", {}).get("name") == "kforth_web"
               for name in result.get("filenames", []) if name.endswith(".wasm")]
    OUT.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(module, OUT / "kforth.wasm")
    for path in WEB.iterdir():
        if path.suffix in {".html", ".css", ".js", ".svg"}:
            shutil.copyfile(path, OUT / path.name)
    print(f"Built {OUT} ({module.stat().st_size:,} bytes of Wasm)")


if __name__ == "__main__":
    build()
