"""Exercise the resource ABI and compiled test protocol on Apple Silicon."""
from pathlib import Path
import os
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
CLI = Path(os.getenv("KFORTH_BIN", ROOT / "target/debug/kforth")).resolve()
ARM = "arm64-macos-direct"


class Resources(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.cwd = Path(temp.name)

    def cli(self, *args):
        return subprocess.run([CLI, *args], cwd=self.cwd, capture_output=True, timeout=90)

    def test_owned_commands(self):
        for name, expected in [("borrowed", 10), ("buffer", 42), ("cells", 10),
                               ("retained", 401), ("byte-span", 2)]:
            for target in ("native", ARM):
                with self.subTest(fixture=name, target=target):
                    p = self.cli("build", ROOT / f"tests/fixtures/{name}.kf", "--target", target)
                    self.assertEqual(p.returncode, 0, p.stderr)
                    self.assertEqual(subprocess.check_output([p.stdout.strip()]), f"{expected}\n".encode())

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
