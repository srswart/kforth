#!/usr/bin/env python3
"""Install the kforth command for this user from source or a portable kit."""
import argparse
from contextlib import contextmanager
import hashlib
import json
import os
import re
import platform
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
        if receipt.is_file() and receipt.stat().st_size <= 146 and (dest.is_file() or not dest.exists()):
            stamp = receipt.read_bytes()
            observed = digest(dest).encode("ascii") if dest.is_file() else b"-"
            if len(stamp) == 64 and stamp == observed:
                return
            # An interrupted installer may have stopped on either side of the executable rename.
            pending = re.fullmatch(rb"kforth-pending\n([a-f0-9]{64}|-)\n([a-f0-9]{64}|-)\n", stamp)
            if pending and observed in pending.groups():
                return
    raise RuntimeError(f"refusing to change {dest} without a matching installer receipt. "
                       "Keep your files and choose a different --prefix.")


@contextmanager
def prefix_lock(folder):
    if sys.platform not in ("darwin", "linux"):
        yield
        return
    import fcntl
    fd = os.open(folder, os.O_RDONLY)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX)
        yield
    finally:
        os.close(fd)


def publish(dest, receipt, staged, work):
    with prefix_lock(dest.parent):
        check_destination(dest, receipt)
        stamp = work / "receipt"
        if sys.platform in ("darwin", "linux"):
            old = digest(dest) if dest.exists() else "-"
            new = digest(staged) if staged else "-"
            stamp.write_text(f"kforth-pending\n{old}\n{new}\n", encoding="ascii")
            stamp.replace(receipt)
        if staged is None:
            dest.unlink(missing_ok=True)
            receipt.unlink(missing_ok=True)
        else:
            stamp.write_bytes(digest(staged).encode("ascii"))
            staged.replace(dest)
            stamp.replace(receipt)


def verify(path):
    version = subprocess.check_output([path, "--version"], text=True, timeout=10).strip()
    stack = subprocess.check_output([path, "repl"], input="3 4 + dup *\n",
                                    text=True, timeout=10).strip()
    if not version.startswith("kforth ") or stack != "[ 49 ]":
        raise RuntimeError("The candidate failed the version or REPL check.")
    return version


def verify_direct(path, work, target):
    source = work / "arm64-smoke.kf"
    source.write_text(": main ( -- i32 ) 1 buffer &mut 0 42 b! & 0 b@ nip ;\n")
    result = subprocess.run([path, "build", source, "--target", target],
                            cwd=work, capture_output=True, text=True, timeout=90)
    if result.returncode:
        raise RuntimeError(f"{target} link smoke failed: {result.stderr.strip()}")
    program = Path(result.stdout.strip())
    if not program.is_absolute() or subprocess.check_output([program], cwd=work, timeout=10) != b"42\n":
        raise RuntimeError(f"{target} runtime smoke expected 42.")


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--prefix", type=Path, default=DEFAULT,
                        help="install in PREFIX/bin (default prefix: %(default)s)")
    options = parser.add_mutually_exclusive_group()
    options.add_argument("--offline", action="store_true", help="use only cached Cargo dependencies")
    options.add_argument("--uninstall", action="store_true", help="remove this managed installation")
    parser.add_argument("--zed", action="store_true",
                        help="check editor support and show the local Zed extension directory")
    verification = parser.add_mutually_exclusive_group()
    verification.add_argument("--verify-arm64", action="store_true",
                        help="link and run a resource command with the staged compiler before installing")
    verification.add_argument("--verify-linux-direct", action="store_true",
                        help="require a matching GNU/Linux native-direct compile and execution before installation")
    args = parser.parse_args()
    if args.verify_arm64 and (sys.platform, platform.machine()) != ("darwin", "arm64"):
        parser.error("--verify-arm64 requires an Apple Silicon macOS host")
    folder = args.prefix.expanduser().absolute() / "bin"
    dest, receipt = folder / NAME, folder / ".kforth.sha256"
    if folder.is_dir():
        with prefix_lock(folder):
            check_destination(dest, receipt)
    if args.uninstall:
        if dest.exists() or receipt.exists():
            with tempfile.TemporaryDirectory(dir=folder) as temp:
                publish(dest, receipt, None, Path(temp))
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
        direct_target = "arm64-macos-direct"
        linux_target = {"aarch64":"arm64-linux-direct", "x86_64":"x86_64-linux-direct"}.get(platform.machine())
        if (ROOT / "linux-runtime.json").is_file() or args.verify_linux_direct:
            if not linux_target or sys.platform != "linux":
                raise RuntimeError("Linux kit requires a matching GNU/Linux host.")
            direct_target = linux_target
            manifest = ROOT / "linux-runtime.json"
        packaged = manifest.is_file() and not (ROOT / "Cargo.toml").is_file()
        if packaged:
            kit = json.loads(manifest.read_text(encoding="utf-8"))
            if not isinstance(kit, dict) or kit.get("compiler_sha256") != digest(staged):
                raise RuntimeError("Native kit compiler identity mismatch.")
            actual = json.loads(subprocess.check_output(
                [staged, "build", "--runtime-info", direct_target], timeout=15))
            if actual != kit.get("runtime"):
                raise RuntimeError("Native kit runtime identity mismatch.")
        version = verify(staged)
        if args.zed:
            # Earlier releases of 0.12.0 have the same version but lack one or both servers.
            help_text = subprocess.check_output([staged, "--help"], text=True, timeout=10)
            for tool in ("lsp", "dap"):
                if f"kforth {tool} [--stdio]" not in help_text:
                    raise RuntimeError(f"{version} lacks {tool} support. Rebuild from the current checkout.")
        sdk_present = packaged and direct_target == "arm64-macos-direct" and Path("/usr/bin/xcrun").is_file() and subprocess.run(
            ["/usr/bin/xcrun", "--sdk", "macosx", "--show-sdk-path"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode == 0
        if (args.verify_arm64 or args.verify_linux_direct or sdk_present
                or (packaged and direct_target == linux_target and Path("/usr/bin/cc").is_file())):
            verify_direct(staged, Path(temp), direct_target)
        publish(dest, receipt, staged, Path(temp))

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
