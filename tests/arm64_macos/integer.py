"""Run the integer-command acceptance gate on Apple Silicon after cargo build --locked."""
import os
import platform
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CLI = Path(os.getenv("KFORTH_BIN", ROOT / "target/debug/kforth")).resolve()
from native_host import TARGET


class Commands(unittest.TestCase):
    def setUp(self):
        self.assertIsNotNone(TARGET)
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.cwd = Path(temp.name)
        self.src = self.cwd / "command with spaces.kf"

    def build(self, target=TARGET, *options, env=None):
        return subprocess.run([CLI, "build", self.src, "--target", target, *options],
                              cwd=self.cwd, env=env, capture_output=True, timeout=90)

    def artifact(self, target=TARGET):
        build = self.build(target)
        self.assertEqual(build.returncode, 0, build.stderr.decode())
        return Path(os.fsdecode(build.stdout.strip()))

    def compare(self, source, stdout, stderr=b"", failure=None):
        self.src.write_text(source)
        for target in ("native", TARGET):
            with self.subTest(target=target, source=source[:70]):
                p = subprocess.run([self.artifact(target)], capture_output=True, timeout=10)
                self.assertEqual(p.stdout, stdout)
                if failure:
                    self.assertEqual(p.returncode, 101)
                    self.assertIn(failure, p.stderr)
                else:
                    self.assertEqual((p.returncode, p.stderr), (0, stderr))

    def test_publication(self):
        self.src.write_text(': main ( -- i32 ) 49 ;')
        path = self.artifact()
        self.assertTrue(path.is_absolute())
        moved = self.cwd / "standalone"
        shutil.copy2(path, moved)
        p = subprocess.run([moved], cwd=self.cwd, env={"PATH": ""}, capture_output=True)
        self.assertEqual((p.returncode, p.stdout, p.stderr), (0, b"49\n", b""))
        if platform.system() == "Linux":
            import sys
            sys.path.insert(0,str(ROOT/"tests/linux_direct"))
            from inspection import inspect
            inspect(moved,TARGET)
            return
        self.assertIn(b"arm64", subprocess.check_output(["file", moved]))
        self.assertIn(b"EXECUTE", subprocess.check_output(["otool", "-hv", moved]))
        deps = subprocess.check_output(["otool", "-L", moved]).splitlines()[1:]
        self.assertEqual([line.split()[0] for line in deps], [b"/usr/lib/libSystem.B.dylib"])
        self.assertIn(b"minos 13.0", subprocess.check_output(["otool", "-l", moved]))
        subprocess.run(["codesign", "--verify", moved], check=True)
        bad_env = dict(os.environ, DEVELOPER_DIR=str(self.cwd / "missing-sdk"))
        failed = self.build(env=bad_env)
        self.assertNotEqual(failed.returncode, 0)
        self.assertEqual(failed.stdout, b"")
        self.assertEqual(path.read_bytes(), moved.read_bytes())
        self.src.write_text((ROOT / "tests/fixtures/interactive.kf").read_text())
        rejected = self.build(env=bad_env)
        self.assertNotEqual(rejected.returncode, 0)
        self.assertEqual(rejected.stdout, b"")
        for part in (b"interact", b"interactive browser session", b"byte"):
            self.assertIn(part, rejected.stderr)

    def test_entry_routes(self):
        project = self.cwd / "a project"
        bundle = self.cwd / "snapshot.kfb"
        subprocess.run([CLI, "init", project], cwd=self.cwd, capture_output=True, check=True)
        subprocess.run([CLI, "project", "bundle", project, bundle], cwd=self.cwd,
                       capture_output=True, check=True)
        library = self.cwd / "math.kf"
        library.write_text("module: Extra pub : twice! ( i32 -- i32 ) 2* ; ;module")
        self.src.write_text("use: Extra : main ( -- i32 ) 21 twice! ;")
        for selection in ([self.src, "--lib", library], ["--project", project],
                          ["--bundle", bundle, "--lock", project / "kforth.lock"]):
            p = subprocess.run([CLI, "build", *selection, "--target", TARGET],
                               cwd=self.cwd, capture_output=True, check=True)
            self.assertEqual(subprocess.check_output([p.stdout.strip()]), b"42\n")
        self.src.write_text("use: Numeric : main ( -- i32 ) 55 -2 42 clamp ;")
        p = self.build(TARGET, "--stdlib", "numeric")
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(subprocess.check_output([p.stdout.strip()]), b"42\n")

    def test_checked_surface(self):
        self.src.write_text(': unreachable ( -- String ) "x" string ; : main ( -- i32 ) 49 ;')
        self.assertEqual(subprocess.check_output([self.artifact()]), b"49\n")
        self.src.write_text(": main ( -- r i32 ) ensures{ r 0 > } 49 ;")
        self.assertEqual(subprocess.check_output([self.artifact()]), b"49\n")
        p = self.build(TARGET, "--contracts=trap")
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(subprocess.check_output([p.stdout.strip()]), b"49\n")
        self.src.write_text(": other ( -- i32 ) 1 ;")
        self.assertIn(b"private main", self.build().stderr)
        self.src.write_text((ROOT / "tests/fixtures/loan-error.kf").read_text())
        p = self.build(env=dict(os.environ, DEVELOPER_DIR="/missing"))
        self.assertNotEqual(p.returncode, 0)
        self.assertIn(b"borrow", p.stderr)
        self.assertEqual(p.stdout, b"")

    def test_calls_and_control(self):
        for fixture, n in [("examples/math.kf", 49), ("tests/fixtures/direct-branches.kf", 4),
                           ("tests/fixtures/direct-depth.kf", 12), ("tests/fixtures/staged.kf", 43),
                           ("tests/fixtures/quotation.kf", 42), ("tests/fixtures/direct-loops.kf", 6)]:
            self.compare((ROOT / fixture).read_text(), f"{n}\n".encode())
        count = 32
        self.compare(": sum ( " + "i32 " * count + "-- i32 ) " + "+ " * (count - 1) +
                     "; : main ( -- i32 ) 90 " + " ".join(map(str, range(count))) +
                     " sum + ;", b"586\n")
        self.compare(": flip ( i32 i32 -- i32 ) 2 >r BEGIN swap r> 1- dup >r 0= UNTIL "
                     "r> drop - ; : main ( -- i32 ) 3 7 flip ;", b"-4\n")

    def test_large_frame(self):
        # Cross both the scaled LDR/STR displacement and the CBZ branch range.
        self.src.write_text(": flag ( -- i32 ) 1 ; : main ( -- i32 ) flag IF 0 " +
                            "1+ " * 50000 + " ELSE 2 THEN ;")
        self.assertEqual(subprocess.check_output([self.artifact()]), b"50000\n")

    def test_integer_commands(self):
        for body, n in [("-7 3 /mod -", 1), ("-2147483648 -1 /", -2147483648),
                        ("2147483647 2147483647 2147483647 */", 2147483647),
                        ("2 3 < 42 and", 42), ("2 3 < 1 and 42 and", 0),
                        ("2147483647 1+", -2147483648), ("-1 1 rshift", 2147483647),
                        ("-3 2/", -2), ("-1 1 u>", -1), ("0 -1 2 within", -1)]:
            self.compare(f": main ( -- i32 ) {body} ;", f"{n}\n".encode())
        self.compare(": main ( -- i32 ) 0 emit 128578 emit -7 . cr 49 ;",
                     b"\x00" + "🙂-7 \n".encode(), b"result: 49\n")
        self.compare(": main ( -- i32 ) 2048 BEGIN dup 0> WHILE 128578 emit 1- REPEAT ;",
                     "🙂".encode() * 2048, b"result: 0\n")
        for body, reason in [("1 0 /", b"division by zero"), ("3 32 lshift", b"shift count"),
                             ("3 -1 rshift", b"shift count"), ("55296 emit 1", b"Unicode scalar"),
                             ("8193 BEGIN dup 0> WHILE 65 emit 1- REPEAT", b"output exceeds 8 KiB")]:
            self.compare(f": fail ( -- i32 ) 65 emit {body} ; : main ( -- i32 ) fail ;",
                         b"", failure=reason)


if __name__ == "__main__":
    unittest.main()
