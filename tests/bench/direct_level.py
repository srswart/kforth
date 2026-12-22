#!/usr/bin/env python3
"""Run an existing qualification command against one direct optimization level."""
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile

if len(sys.argv) < 3 or sys.argv[1] not in ("0", "1"):
    sys.exit("usage: direct_level.py 0|1 COMMAND [ARGS...]")
level = sys.argv[1]
compiler = Path(os.environ.get("KFORTH", Path(__file__).resolve().parents[2] / "target/release/kforth")).resolve()
with tempfile.TemporaryDirectory() as tmp:
    wrapper = Path(tmp) / "kforth"
    # Some offline controls deliberately clear PATH and all provider settings.
    wrapper.write_text(f"""#!/bin/sh
case "$1" in
    build|test)
        prev=
        for arg do
            if [ "$prev" = --target ]; then
                case "$arg" in *-direct) set -- "$@" --opt={level} ;; esac
                break
            fi
            prev="$arg"
        done ;;
esac
exec {shlex.quote(str(compiler))} "$@"
""")
    wrapper.chmod(0o755)
    sys.exit(subprocess.run(sys.argv[2:], env=dict(os.environ, KF_TEST_OPT=level,
                            KFORTH_BIN=str(wrapper), KFORTH=str(wrapper))).returncode)
