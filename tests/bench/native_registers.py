"""Link each combination of private calls and fused branches to the C ABI sentinel."""
import argparse
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
RUNTIME = ROOT / "src/backend/arm64_macos"
TEST = "backend::arm64_macos::register_controls::write_native_register_controls"


def qualify(work):
    runner = os.environ.get("KF_NATIVE_LIB_TEST")
    if runner:
        generate = [runner, TEST, "--ignored"]
    else:
        generate = ["cargo", "test", "--locked", "--lib", TEST, "--", "--ignored"]
    subprocess.run(generate, cwd=ROOT, env=dict(os.environ, KF_REGISTER_DIR=str(work)), check=True)

    observations = []
    for name in ["00", "10", "01", "11", "missing-restore"]:
        asm = work / f"{name}.s"
        if name == "missing-restore":
            text = (work / "11.s").read_text()
            restore = "mov rbx,[rbp-32]" if platform.machine() == "x86_64" else "ldur x19, [x29, #-32]"
            assert restore in text
            asm.write_text(text.replace(restore, "nop"))
        exe = work / name
        subprocess.run([
            "cc", "-std=c11", "-O2", "-I", RUNTIME, ROOT / "tests/bench/native_registers.c",
            asm, RUNTIME / "context.c", work / "runtime.a", "-pthread", "-ldl", "-lm", "-o", exe,
        ], check=True)
        result = subprocess.run([exe], capture_output=True, timeout=10)
        expected = 2 if name == "missing-restore" else 0
        assert result.returncode == expected, (name, result)
        observations.append(dict(variant=name, exit=result.returncode))
    return dict(machine=platform.machine(), os=platform.system(), outcomes=observations)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        args.json.write_text(json.dumps(qualify(Path(tmp)), indent=2) + "\n")
