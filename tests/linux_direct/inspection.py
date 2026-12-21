"""Inspect a Linux executable without loading it."""
import os
from pathlib import Path
import re
import subprocess


def inspect(path, target):
    def readelf(option):
        return subprocess.check_output(["readelf", "-W", option, path], text=True,
                                       env=dict(os.environ, LC_ALL="C"))
    header, segments, dynamic = map(readelf, ("-h", "-l", "-d"))
    machine = {"arm64-linux-direct": "AArch64",
               "x86_64-linux-direct": "Advanced Micro Devices X86-64"}[target]
    assert "ELF64" in header and re.search(r"Type:\s+DYN\b", header)
    assert re.search(r"Machine:\s+" + re.escape(machine) + "$", header, re.M)
    stack, = (line for line in segments.splitlines() if "GNU_STACK" in line)
    assert " RWE " not in stack and " RW " in stack
    assert "(RPATH)" not in dynamic and "(RUNPATH)" not in dynamic and "(TEXTREL)" not in dynamic
    loader, = re.findall(r"Requesting program interpreter: ([^\]]+)", segments)
    assert Path(loader).is_absolute()
    deps = re.findall(r"Shared library: \[([^\]]+)\]", dynamic)
    assert "libc.so.6" in deps and set(deps) <= {
        "libc.so.6", "libgcc_s.so.1", "libm.so.6", "libpthread.so.0", "libdl.so.2", "librt.so.1",
        "ld-linux-aarch64.so.1", "ld-linux-x86-64.so.2"}
    versions = set(re.findall(r"Name: GLIBC_([0-9.]+)", readelf("-V")))
    return dict(machine=machine, loader=loader, dependencies=deps, stack="RW",
                required_glibc=sorted(versions,key=lambda v: tuple(map(int,v.split(".")))))
