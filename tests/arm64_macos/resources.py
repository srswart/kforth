"""Exercise the resource ABI and compiled test protocol on Apple Silicon."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
CLI = Path(os.getenv("KFORTH_BIN", ROOT / "target/debug/kforth")).resolve()
from native_host import TARGET as ARM


class Resources(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.cwd = Path(temp.name)

    def cli(self, *args):
        return subprocess.run([CLI, *args], cwd=self.cwd, capture_output=True, timeout=90)

    def test_owned_commands(self):
        for name, expected in [("borrowed", 10), ("buffer", 42), ("cells", 10),
                               ("retained", 404), ("byte-span", 2)]:
            for target in ("native", ARM):
                with self.subTest(fixture=name, target=target):
                    p = self.cli("build", ROOT / f"tests/fixtures/{name}.kf", "--target", target)
                    self.assertEqual(p.returncode, 0, p.stderr)
                    self.assertEqual(subprocess.check_output([p.stdout.strip()]), f"{expected}\n".encode())

    def test_discarded_state_has_no_commit_limit(self):
        src = self.cwd / "discard.kf"
        body = (ROOT / "tests/fixtures/retained.kf").read_text()
        src.write_text(body + "\ntest: local T{ exceed -> 0 }T T{ n @ -> 3 }T ;")
        for target in ("native", ARM):
            p = self.cli("test", src, "--target", target)
            self.assertEqual((p.returncode, p.stdout), (0, b"2 passed, 0 failed\n"), p.stderr)

    def test_owned_text(self):
        src = self.cwd / "text.kf"
        src.write_text(': bytes ( -- Buffer ) "é!" string & utf8-bytes nip ;\n'
                       ': prefix ( i32 -- String ) >r "é!" string & r> utf8-prefix nip ;\n'
                       'test: text T{ bytes & 1 b@ nip -> 169 }T T{ 1 prefix drop -> trap }T '
                       'T{ 2 prefix & 0 utf8@ nip -> 195 }T ;')
        for target in ("native", ARM):
            p = self.cli("test", src, "--target", target)
            self.assertEqual((p.returncode, p.stdout), (0, b"3 passed, 0 failed\n"), p.stderr)

    def test_trap_then_success_in_one_batch(self):
        src = self.cwd / "batch.kf"
        src.write_text("0 variable n\nlaw: clean ( x i32 -- i32 ) x 0= IF "
                       "9 n ! 65 emit 1 buffer >r 1 0 / r> drop ELSE n @ 0= THEN ;")
        # Build via the actual test dispatcher. The seeded zero is a counterexample.
        p = self.cli("test", src, "--target", ARM, "--seed", "42")
        self.assertEqual(p.returncode, 1, p.stdout)
        self.assertIn(b"division by zero", p.stderr)
        runner, = self.cwd.glob(f"target/kforth/*/test-{ARM}/harness/program")
        batch = subprocess.run([runner, "0", "0", "1", "0", "1"], capture_output=True)
        self.assertEqual((batch.returncode, batch.stdout, batch.stderr),
                         (0, b"trap division by zero\n[-1]\n" * 2, b""))
        malformed = subprocess.run([runner, "0", "1,"], capture_output=True)
        self.assertEqual((malformed.returncode, malformed.stdout), (2, b""))

    def test_embedded_archive_and_loan_diagnostics(self):
        moved = self.cwd / "compiler"
        shutil.copy2(CLI, moved)
        env = dict(os.environ, PATH=("/usr/bin:/bin" if "linux" in ARM else ""), CARGO="/missing/cargo", RUSTC="/missing/rustc")
        p = subprocess.run([moved, "build", ROOT / "tests/fixtures/borrowed.kf",
                            "--target", ARM], env=env, cwd=self.cwd, capture_output=True)
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(subprocess.check_output([p.stdout.strip()], env=env), b"10\n")
        env["DEVELOPER_DIR"] = "/missing/developer"
        for fixture in ("loan-error", "stack-loan-error"):
            errors = []
            for target in ("native", ARM):
                p = subprocess.run([moved, "build", ROOT / f"tests/fixtures/{fixture}.kf",
                                    "--target", target], env=env, cwd=self.cwd, capture_output=True)
                self.assertNotEqual(p.returncode, 0)
                self.assertEqual(p.stdout, b"")
                errors.append(p.stderr)
            self.assertIn(b"borrow", errors[0])
            self.assertEqual(*errors)

    def test_probes(self):
        for seed in (42, 179):
            for name in ("byte-span", "isolation"):
                src = ROOT / "tests/fixtures/byte-span.kf"
                if name == "isolation":
                    src = self.cwd / "probes.kf"
                    src.write_text("0 variable n\n"
                                   ": dirty ( -- i32 ) 9 n ! 1 buffer drop 65 emit 1 0 / ;\n"
                                   "test: probes T{ dirty -> trap }T T{ n @ 2 -> 0 2 }T ;\n"
                                   "law: fresh ( x i32 -- i32 ) x n @ + x n ! x = ;")
                reference = self.cli("test", src, "--seed", str(seed), "--target", "native")
                self.assertEqual(reference.returncode, 0, reference.stderr)
                p = self.cli("test", src, "--seed", str(seed), "--target", ARM)
                self.assertEqual((p.returncode, p.stdout, p.stderr), (0, reference.stdout, b""))
        src.write_text("test: wrong T{ 1 2 -> 2 1 }T ;")
        p = self.cli("test", src, "--target", ARM)
        self.assertNotEqual(p.returncode, 0)
        self.assertIn(b"expected [2, 1], actual [1, 2]", p.stderr)


if __name__ == "__main__":
    unittest.main()
