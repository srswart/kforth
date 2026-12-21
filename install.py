#!/usr/bin/env python3
"""Install the kforth command for this user from source or a portable kit."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent
WINDOWS = os.name == "nt"
NAME = "kforth.exe" if WINDOWS else "kforth"
DEFAULT = (Path(os.environ.get("LOCALAPPDATA", Path.home() / "AppData/Local")) / "kforth"
           if WINDOWS else Path.home() / ".local")


def executable(offline):
    if not (ROOT / "Cargo.toml").is_file():
        if (ROOT / NAME).is_file():
            return ROOT / NAME
        raise RuntimeError("Extract the complete kforth source or binary kit first.")
    if not shutil.which("cargo"):
        raise RuntimeError("Building kforth requires Cargo. Install stable Rust from https://rustup.rs/ and reopen your terminal.")
    command = ["cargo", "build", "--bin", "kforth", "--release",
               "--frozen" if offline else "--locked", "--message-format=json-render-diagnostics"]
    output = subprocess.check_output(command, cwd=ROOT, encoding="utf-8")
    for line in output.splitlines():
        event = json.loads(line)
        if (event["reason"] == "compiler-artifact" and event["target"]["name"] == "kforth"
                and event["executable"]):
            return Path(event["executable"])
    raise RuntimeError("Cargo reported no kforth executable.")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check_destination(dest, receipt):
    if not dest.is_symlink() and not receipt.is_symlink():
        if not dest.exists() and not receipt.exists():
            return
        if (dest.is_file() and receipt.is_file() and receipt.stat().st_size == 64
                and receipt.read_bytes() == digest(dest).encode("ascii")):
            return
    raise RuntimeError(f"refusing to change {dest} without a matching installer receipt. "
                       "Keep your files and choose a different --prefix.")


def verify(path):
    version = subprocess.check_output([path, "--version"], text=True, timeout=10).strip()
    stack = subprocess.check_output([path, "repl"], input="3 4 + dup *\n",
                                    text=True, timeout=10).strip()
    if not version.startswith("kforth ") or stack != "[ 49 ]":
        raise RuntimeError("The candidate failed the version or REPL check.")
    return version


def verify_arm64(path, work):
    source = work / "arm64-smoke.kf"
    source.write_text(": main ( -- i32 ) 1 buffer &mut 0 42 b! & 0 b@ nip ;\n")
    result = subprocess.run([path, "build", source, "--target", "arm64-macos-direct"],
                            cwd=work, capture_output=True, text=True, timeout=90)
    if result.returncode:
        raise RuntimeError(f"ARM64 link smoke failed: {result.stderr.strip()}")
    program = Path(result.stdout.strip())
    if not program.is_absolute() or subprocess.check_output([program], cwd=work, timeout=10) != b"42\n":
        raise RuntimeError("ARM64 runtime smoke expected 42.")


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--prefix", type=Path, default=DEFAULT,
                        help="install in PREFIX/bin (default prefix: %(default)s)")
    options = parser.add_mutually_exclusive_group()
    options.add_argument("--offline", action="store_true", help="use only cached Cargo dependencies")
    options.add_argument("--uninstall", action="store_true", help="remove this managed installation")
    parser.add_argument("--zed", action="store_true",
                        help="check editor support and show the local Zed extension directory")
    parser.add_argument("--verify-arm64", action="store_true",
                        help="link and run a resource command with the staged compiler before installing")
    args = parser.parse_args()
    folder = args.prefix.expanduser().absolute() / "bin"
    dest, receipt = folder / NAME, folder / ".kforth.sha256"
    check_destination(dest, receipt)
    if args.uninstall:
        if dest.exists():
            dest.unlink()
            receipt.unlink()
            print(f"Removed {dest}")
        else:
            print(f"No installation at {dest}")
        return

    extension = ROOT / "editors" / "zed"
    if args.zed and not (extension / "extension.toml").is_file():
        raise RuntimeError("--zed needs a source checkout with editors/zed.")
    source = executable(args.offline)
    folder.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=folder) as temp:
        staged = Path(temp) / NAME
        shutil.copyfile(source, staged)
        staged.chmod(0o755)
        manifest = ROOT / "arm64-runtime.json"
        if manifest.is_file() and not (ROOT / "Cargo.toml").is_file():
            kit = json.loads(manifest.read_text(encoding="utf-8"))
            if kit["compiler_sha256"] != digest(staged):
                raise RuntimeError("ARM64 kit compiler identity mismatch.")
            actual = json.loads(subprocess.check_output(
                [staged, "build", "--runtime-info", "arm64-macos-direct"], timeout=15))
            if actual != kit["runtime"]:
                raise RuntimeError("ARM64 kit runtime identity mismatch.")
        version = verify(staged)
        if args.zed:
            # Earlier releases of 0.12.0 have the same version but lack one or both servers.
            help_text = subprocess.check_output([staged, "--help"], text=True, timeout=10)
            for tool in ("lsp", "dap"):
                if f"kforth {tool} [--stdio]" not in help_text:
                    raise RuntimeError(f"{version} lacks {tool} support. Rebuild from the current checkout.")
        if args.verify_arm64:
            verify_arm64(staged, Path(temp))
        stamp = Path(temp) / receipt.name
        stamp.write_bytes(digest(staged).encode("ascii"))
        check_destination(dest, receipt)
        staged.replace(dest)
        stamp.replace(receipt)

    print(f"Installed {version} at {dest}")
    found = shutil.which("kforth")
    if not found or not dest.samefile(found):
        if WINDOWS:
            print(f"Add {folder} to the front of your user Path, then reopen your terminal.")
        else:
            print(f'For this shell, run  export PATH={shlex.quote(str(folder))}:"$PATH"')
    if args.zed:
        print(f"Zed: run 'zed: install dev extension' and select {extension}")
        print("Reopen the worktree after changing PATH. See docs/tech-direction/zed.md.")
    print("Start with  kforth repl")


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, subprocess.SubprocessError, ValueError) as error:
        sys.exit(f"kforth installer failed: {error}")
