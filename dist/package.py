"""Build a portable CLI and offline playground in a new directory."""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
NAME = "kforth.exe" if os.name == "nt" else "kforth"


def notices(host=None):
    # Only the native host and browser artifacts are in this distribution.
    host = host or next(line.split()[1] for line in subprocess.check_output(
        ["rustc", "-vV"], text=True).splitlines() if line.startswith("host:"))
    packages = {}
    for target in (host, "wasm32-unknown-unknown"):
        metadata = subprocess.check_output(
            ["cargo", "metadata", "--locked", "--filter-platform", target,
             "--format-version", "1"], cwd=ROOT)
        for package in json.loads(metadata)["packages"]:
            if package["source"] is not None:
                packages[package["id"]] = package
    for package in packages.values():
        folder = Path(package["manifest_path"]).parent
        # The published wasm-tools crates omit the workspace license file.
        if package["name"] in {"wasm-encoder", "wasmparser"}:
            license_file = ROOT / "dist/wasm-tools.LICENSE-MIT"
        elif package["name"] in {"wasmi", "wasmi_core", "wasmi_collections", "wasmi_ir"}:
            # wasmi-labs/wasmi at 50ac76771d631f642e8c4c61bf44c99546024461.
            license_file = ROOT / "dist/wasmi.LICENSE-MIT"
        else:
            names = ["LICENSE-MIT", "LICENSES/MIT.txt", "LICENSE-MIT.txt",
                     "license-mit", "LICENSE", "LICENSE.txt"]
            license_file = next((folder / name for name in names if (folder / name).is_file()), None)
            if license_file is None:
                raise ValueError(f"Review the license for {package['id']}")
        yield f'{package["name"]} {package["version"]}\n{license_file.read_text(encoding="utf-8")}'
        if package["name"] == "ring":
            for name in ("LICENSE-BoringSSL", "LICENSE-other-bits"):
                yield (folder / name).read_text(encoding="utf-8")
        unicode_license = folder / "LICENSE-UNICODE"
        if unicode_license.exists():
            yield unicode_license.read_text(encoding="utf-8")


def comparison(out):
    """Embed both real builds so the comparison page also works offline."""
    examples = {}
    with tempfile.TemporaryDirectory() as work:
        for name in ["math", "numbers"]:
            source = out / (name + ".kf")
            entry = {"source": source.read_text(encoding="utf-8")}
            for key, target in [("rust", "wasm"), ("direct", "wasm-direct")]:
                path = subprocess.check_output(
                    [out / NAME, "build", source, "--target", target], cwd=work, text=True)
                data = Path(path.strip()).read_bytes()
                entry[key] = base64.b64encode(data).decode("ascii")
            examples[name] = entry
    template = (ROOT / "docs/evaluations/phase-15.template.html").read_text(encoding="utf-8")
    payload = json.dumps(examples).replace("<", r"\u003c")
    (out / "phase-15.html").write_text(template.replace("/*COMPILED_EXAMPLES*/", payload),
                                      encoding="utf-8")


def package(out):
    out.mkdir(parents=True)
    with tempfile.TemporaryDirectory() as prefix:
        subprocess.run([sys.executable, ROOT / "install.py", "--prefix", prefix], check=True)
        shutil.copy2(Path(prefix) / "bin" / NAME, out / NAME)
    subprocess.run([sys.executable, ROOT / "web/build.py"], check=True)
    for file in ["install.py", "README.md", "target/kforth.html", "examples/math.kf",
                 "examples/numbers.kf", "examples/clamp.kf", "examples/ranges.kf",
                 "examples/sequence-sum.kf", "examples/word-frequency.kf",
                 "examples/sequence-demo.kf", "examples/map-demo.kf", "stdlib/numeric.kf",
                 "stdlib/text.kf", "stdlib/bytes.kf", "stdlib/sequences.kf", "stdlib/maps.kf"]:
        shutil.copy2(ROOT / file, out)
    library = out / "examples/library"
    library.mkdir(parents=True)
    for name in ["kforth.project", "kforth.lock", "combined.kf", "difference.kf",
                 "base.kfp", "double.kfp", "triple.kfp", "base.kf", "double.kf", "triple.kf"]:
        shutil.copy2(ROOT / "examples/library" / name, library)
    comparison(out)


    arm = platform.system() == "Darwin" and platform.machine() == "arm64"
    linux_target = {"aarch64":"arm64-linux-direct", "x86_64":"x86_64-linux-direct"}.get(platform.machine())
    linux = platform.system() == "Linux" and platform.libc_ver()[0] == "glibc" and linux_target is not None
    direct_target = linux_target if linux else "arm64-macos-direct"
    host = None
    if arm or linux:
        shutil.copy2(ROOT / "tests/fixtures/buffer.kf", out)
        doc = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()) / "share/doc/rust"
        shutil.copy2(doc / "COPYRIGHT-library.html", out)
        shutil.copytree(doc / "licenses", out / "licenses")
        manifest = {
            "runtime": json.loads(subprocess.check_output([out / NAME, "build", "--runtime-info", direct_target])),
            "compiler_sha256": hashlib.sha256((out / NAME).read_bytes()).hexdigest(),
            "build_os": platform.freedesktop_os_release()["PRETTY_NAME"] if linux else platform.mac_ver()[0],
            "notices": ["THIRD-PARTY.txt", "COPYRIGHT-library.html", *sorted(p.relative_to(out).as_posix() for p in (out / "licenses").glob("*") if p.is_file())],
        }
        host = manifest["runtime"]["target"]
        if linux:
            manifest.update(libc=platform.libc_ver(), kernel=platform.release(),
                            cc=subprocess.check_output(["/usr/bin/cc","--version"],text=True).splitlines()[0])
        else:
            manifest["packaging_sdk"] = subprocess.check_output(["/usr/bin/xcrun","--sdk","macosx","--show-sdk-version"],text=True).strip()
        (out / ("linux-runtime.json" if linux else "arm64-runtime.json")).write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")

    (out / "THIRD-PARTY.txt").write_text("\n\n".join(notices(host)), encoding="utf-8")
    with tempfile.TemporaryDirectory() as prefix:
        subprocess.run([sys.executable, out / "install.py", "--prefix", prefix, *(["--verify-linux-direct"] if linux else ["--verify-arm64"] if arm else [])],
                       env=dict(os.environ, PATH="/usr/bin:/bin" if linux else "", CARGO="/absent/cargo", RUSTC="/absent/rustc"), check=True)
        subprocess.run([Path(prefix) / "bin" / NAME, "check", "--project", library],
                       env=dict(os.environ, PATH=""), check=True)
        subprocess.run([Path(prefix) / "bin" / NAME, "check", out / "math.kf"], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="new directory for the kit")
    package(parser.parse_args().directory.absolute())
