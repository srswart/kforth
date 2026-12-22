"""Run the public benchmark CLI against observable good and bad programs."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

RUNNER = Path(__file__).resolve().parents[2] / "bench/run.py"


@unittest.skipIf(os.name == "nt", "POSIX compiler fixtures")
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

    def test_worker_order_and_missing_required_target(self):
        with tempfile.TemporaryDirectory() as folder:
            work = Path(folder)
            compiler = work / "compiler"
            compiler.write_text('#!/bin/sh\nif test "$1" = --version; then echo test; exit; fi\n'
                                'test "$4" != missing || exit 7\necho "$PRODUCT"\n')
            compiler.chmod(0o755)
            exe = work / "program"
            exe.write_text("#!/bin/sh\necho 96849353\n")
            exe.chmod(0o755)
            report = work / "result.json"
            cmd = [sys.executable, RUNNER, "--json", report, "--targets", "native,missing", "--par",
                   "--par-runs", "2", "--runs", "1", "--no-python", "mandelbrot"]
            env = dict(os.environ, KFORTH=str(compiler), PRODUCT=str(exe))
            for strict in (True, False):
                args = [*cmd, "--strict"] if strict else cmd
                r = subprocess.run(args, env=env, capture_output=True)
                self.assertEqual(r.returncode, int(strict), r.stderr)
                data = json.loads(report.read_text())
                self.assertFalse(data["passed"])
                self.assertTrue(any(b["target"] == "missing" and b["status"] == "build_failed" for b in data["builds"]))
                paired = [(s["trial"], s["workers"]) for s in data["samples"]
                          if s["target"] == "native" and s["workload"] == "mandelbrot-par"]
                self.assertEqual(paired, [(0, 0), (0, 2), (1, 2), (1, 0)])


if __name__ == "__main__":
    unittest.main()
