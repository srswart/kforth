"""Build a portable CLI and offline playground in a new directory."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
NAME = "kforth.exe" if os.name == "nt" else "kforth"


def notices():
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1"], cwd=ROOT)
    for package in json.loads(metadata)["packages"]:
        if package["source"] is None:
            continue
        folder = Path(package["manifest_path"]).parent
        license_file = folder / "LICENSE-MIT"
        # The published wasm-tools crates omit the workspace license file.
        if package["name"] in {"wasm-encoder", "wasmparser"}:
            license_file = ROOT / "dist/wasm-tools.LICENSE-MIT"
        elif not license_file.exists():
            license_file = folder / "LICENSES/MIT.txt"
        yield f'{package["name"]} {package["version"]}\n{license_file.read_text(encoding="utf-8")}'
        unicode_license = folder / "LICENSE-UNICODE"
        if unicode_license.exists():
            yield unicode_license.read_text(encoding="utf-8")


def package(out):
    out.mkdir(parents=True)
    with tempfile.TemporaryDirectory() as prefix:
        subprocess.run([sys.executable, ROOT / "install.py", "--prefix", prefix], check=True)
        shutil.copy2(Path(prefix) / "bin" / NAME, out / NAME)
    subprocess.run([sys.executable, ROOT / "web/build.py"], check=True)
    for file in ["install.py", "README.md", "target/kforth.html", "examples/math.kf"]:
        shutil.copy2(ROOT / file, out)
    (out / "THIRD-PARTY.txt").write_text("\n\n".join(notices()), encoding="utf-8")

    with tempfile.TemporaryDirectory() as prefix:
        subprocess.run([sys.executable, out / "install.py", "--prefix", prefix],
                       env=dict(os.environ, PATH=""), check=True)
        subprocess.run([Path(prefix) / "bin" / NAME, "check", out / "math.kf"], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="new directory for the kit")
    package(parser.parse_args().directory.absolute())
