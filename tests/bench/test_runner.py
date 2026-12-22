"""Run the public benchmark CLI against observable good and bad programs."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

RUNNER = Path(__file__).resolve().parents[2] / "bench/run.py"


class StrictRunner(unittest.TestCase):
    def test_required_observations(self):
        with tempfile.TemporaryDirectory() as folder:
            work = Path(folder)
            compiler = work / "compiler"
            exe = work / "product"
            compiler.write_text("#!/bin/sh\ncase $1 in --version) echo test;; *) echo \"$PRODUCT\";; esac\n")
            compiler.chmod(0o755)
            report = work / "result.json"
            for body, verdict in [
                ("echo -10284706", "ok"), ("echo 42", "wrong_checksum"), (":", "invalid_output"),
                ("echo junk", "invalid_output"), ("exit 7", "run_failed"), ("exec sleep 2", "timeout"),
            ]:
                with self.subTest(body=body):
                    exe.write_text("#!/bin/sh\n" + body + "\n")
                    exe.chmod(0o755)
                    env = dict(os.environ, KFORTH=str(compiler), PRODUCT=str(exe))
                    p = subprocess.run([sys.executable, RUNNER, "--strict", "--json", report, "--runs", "1",
                                        "--timeout", "1", "--no-python", "xorshift"], env=env, capture_output=True)
                    self.assertEqual(p.returncode, int(verdict != "ok"), p.stderr)
                    sample = json.loads(report.read_text())["samples"][0]
                    self.assertEqual(sample["status"], verdict)
                    self.assertGreater(sample["elapsed_ns"], 0)
            for tool, verdict in [("/usr/bin/false", "build_failed"), (str(work / "absent"), "missing_tool")]:
                p = subprocess.run([sys.executable, RUNNER, "--strict", "--json", report, "--runs", "1",
                                    "--no-python", "xorshift"], env=dict(os.environ, KFORTH=tool), capture_output=True)
                self.assertEqual(p.returncode, 1)
                self.assertEqual(json.loads(report.read_text())["builds"][0]["status"], verdict)


if __name__ == "__main__":
    unittest.main()
