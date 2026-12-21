"""Check the public build/run boundary. Run each Linux target on its matching GNU/Linux host."""
import argparse
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
# ELF e_machine values for the two proposed little-endian, 64-bit command targets.
MACHINE = {"arm64-linux-direct": 183, "x86_64-linux-direct": 62}


def check(compiler, target, work):
    cases = [
        ("examples/math.kf", 0, b"49\n", b""),
        ("tests/fixtures/staged.kf", 0, b"43\n", b""),
        ("tests/fixtures/quotation.kf", 0, b"42\n", b""),
        ("tests/fixtures/output.kf", 0, b"A\n", b"result: 7\n"),
        ("tests/fixtures/divide-zero.kf", 101, b"", b"division by zero"),
    ]
    observations = []
    for file, status, stdout, stderr in cases:
        build = subprocess.run([compiler, "build", ROOT / file, "--target", target], cwd=work,
                               capture_output=True, timeout=90)
        if build.returncode:
            raise RuntimeError(f"{file}: build exited {build.returncode}: {os.fsdecode(build.stderr).strip()}")
        path = Path(os.fsdecode(build.stdout.strip()))
        if not path.is_absolute() or not path.is_file():
            raise ValueError(f"{file} produced an invalid build path: {path}")
        exe = work / "copied command"
        shutil.copy2(path, exe)
        if target in MACHINE:
            with exe.open("rb") as stream:
                header = stream.read(20)
            if (header[:6] != b"\x7fELF\x02\x01" or len(header) != 20
                    or struct.unpack_from("<H", header, 18)[0] != MACHINE[target]):
                raise ValueError(f"{file} produced the wrong ELF class, byte order or architecture")
        p = subprocess.run([exe], cwd=work, env={"PATH": ""}, capture_output=True, timeout=10)
        reason_matches = stderr in p.stderr if status else stderr == p.stderr
        if (p.returncode, p.stdout) != (status, stdout) or not reason_matches:
            raise ValueError(f"{file}: exit {p.returncode}, stdout {p.stdout!r}, stderr {p.stderr!r}")
        observations.append(dict(source=file, target=target, exit=p.returncode, stdout=os.fsdecode(p.stdout),
                                 stderr=os.fsdecode(p.stderr), elf_machine=MACHINE.get(target)))
        print(f"PASS {target} {file}")
    return observations


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=["native", "arm64-macos-direct", *MACHINE])
    parser.add_argument("--compiler", type=Path, default=ROOT / "target/debug/kforth")
    parser.add_argument("--observations", type=Path, help="save observed status, streams and checked ELF machine")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        observations = check(args.compiler.resolve(), args.target, Path(tmp))
    if args.observations:
        args.observations.write_text(json.dumps(observations, indent=2) + "\n")
