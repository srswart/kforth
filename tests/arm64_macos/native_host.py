"""Host-specific choices for the shared native-direct acceptance suite."""
import os
from pathlib import Path
import platform

LINUX = platform.system() == "Linux"
TARGET = {"x86_64": "x86_64-linux-direct", "aarch64": "arm64-linux-direct"}.get(
    platform.machine()) if LINUX else "arm64-macos-direct"


def lib_test(name):
    # An emulator can run the native test executable even when its Rust compiler cannot start.
    runner = os.environ.get("KF_NATIVE_LIB_TEST")
    if runner:
        return [str(Path(runner).resolve()), name, "--ignored"]
    return ["cargo", "test", "--locked", "--lib", name, "--", "--ignored"]
