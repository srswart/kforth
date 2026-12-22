"""Qualify a packaged compiler and its emitted programs in disposable Apple Silicon prefixes."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile

from native_host import LINUX, TARGET as ARM
VERIFY = "--verify-linux-direct" if LINUX else "--verify-arm64"
MANIFEST = "linux-runtime.json" if LINUX else "arm64-runtime.json"
ROOT = Path(__file__).resolve().parents[2]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(args, work, env, *, success=True):
    p = subprocess.run(args, cwd=work, env=env, capture_output=True, timeout=120)
    if (p.returncode == 0) != success:
        raise RuntimeError(f"{args}: exit {p.returncode}: {p.stderr.decode(errors='replace')}")
    return p


def inspect(path, work, env):
    if LINUX:
        sys.path.insert(0, str(ROOT/"tests/linux_direct"))
        from inspection import inspect as inspect_elf
        return inspect_elf(path, ARM)
    def output(*args):
        return run(args, work, env).stdout.decode()
    description = output("/usr/bin/file", "-b", path).strip()
    header = output("/usr/bin/otool", "-hv", path)
    commands = output("/usr/bin/otool", "-l", path)
    deps = [line.strip().split(" (")[0] for line in output("/usr/bin/otool", "-L", path).splitlines()[1:]]
    build = commands.split("cmd LC_BUILD_VERSION\n", 1)[1].split("Load command", 1)[0]
    version = dict(line.strip().split(maxsplit=1) for line in build.splitlines() if len(line.split()) == 2)
    assert "arm64" in description and "EXECUTE" in header and version["minos"] == "13.0"
    assert deps == ["/usr/lib/libSystem.B.dylib"], deps
    run(["/usr/bin/codesign", "--verify", "--strict", path], work, env)
    return dict(file=description, minimum=version["minos"], sdk=version["sdk"],
                dependencies=deps, signature_verified=True)


def qualify(kit, work):
    assert ARM is not None
    private = work / "empty home"
    private.mkdir()
    env = dict(PATH="/usr/bin:/bin" if LINUX else "", HOME=str(private), CARGO="/absent/cargo", RUSTC="/absent/rustc", CARGO_NET_OFFLINE="true")
    prefix = work / "installed tools"
    install = [sys.executable, kit / "install.py", "--prefix", prefix]
    exe = prefix / "bin/kforth"
    receipt = exe.with_name(".kforth.sha256")
    info = json.loads((kit / MANIFEST).read_text())
    assert info["compiler_sha256"] == digest(kit / "kforth")
    assert all((kit / p).is_file() for p in info["notices"])
    run([*install, "--offline", VERIFY], work, env)
    assert receipt.read_text() == digest(exe)
    # A previous managed candidate with a different identity exercises real replacement.
    old = work / "previous kit"
    old.mkdir()
    shutil.copy2(kit / "install.py", old)
    # Distinct, executable earlier candidate for the base CLI installation.
    (old / "kforth").write_text('#!/bin/sh\ncase "$1" in --version) echo "kforth previous";; repl) echo "[ 49 ]";; *) exit 1;; esac\n')
    (old / "kforth").chmod(0o755)
    run([*install, "--uninstall"], work, env)
    run([sys.executable, old / "install.py", "--prefix", prefix], work, env)
    before = digest(exe)
    mismatched = work / "mismatched kit"
    mismatched.mkdir()
    for file in ("install.py", "kforth"):
        shutil.copy2(kit / file, mismatched / file)
    bad_info = dict(info, runtime=dict(info["runtime"], abi="other"))
    (mismatched / MANIFEST).write_text(json.dumps(bad_info))
    rejection = run([sys.executable, mismatched / "install.py", "--prefix", prefix], work, env, success=False)
    assert b"runtime identity mismatch" in rejection.stderr and before == digest(exe) == receipt.read_text()
    failed = run([*install, VERIFY], work, dict(env, PATH="", DEVELOPER_DIR="/missing/sdk"), success=False)
    assert before == digest(exe) == receipt.read_text() and b"failed" in failed.stderr
    run([*install, VERIFY], work, env)
    assert before != digest(exe) == receipt.read_text() == digest(kit / "kforth")
    observed = {}
    copied = work / "standalone"
    copied.mkdir()
    for name, args, answer in [
        ("math", [kit / "math.kf"], b"49\n"), ("buffer", [kit / "buffer.kf"], b"42\n"),
        ("project", ["--project", kit / "examples/library"], b"20\n"),
    ]:
        opt = ["--opt="+os.environ["KF_TEST_OPT"]] if "KF_TEST_OPT" in os.environ else []
        build = run([exe, "build", *args, "--target", ARM, *opt], work, env)
        path = Path(os.fsdecode(build.stdout.strip()))
        assert path.is_absolute() and not build.stderr
        executable = copied / name
        shutil.copy2(path, executable)
        observed[name] = dict(sha256=digest(executable), **inspect(executable, work, env))
        assert run([executable], copied, env).stdout == answer
    run([*install, "--uninstall"], work, env)
    assert not exe.exists() and not receipt.exists()
    shutil.rmtree(work / "target")
    for name, answer in [("math", b"49\n"), ("buffer", b"42\n"), ("project", b"20\n")]:
        p = run([copied / name], copied, dict(env, PATH=""))
        assert (p.stdout, p.stderr) == (answer, b"")
    return dict(compiler=inspect(kit/"kforth",work,env) if LINUX else None,os=platform.freedesktop_os_release()["PRETTY_NAME"] if LINUX else platform.mac_ver()[0], architecture=platform.machine(), kit=info,
                previous_receipt=before, failed_upgrade_status=failed.returncode, programs=observed)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kit", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        print(json.dumps(qualify(args.kit.resolve(), Path(temp).resolve()), indent=2))
