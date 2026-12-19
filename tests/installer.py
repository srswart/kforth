"""Exercise install.py in a disposable prefix, outside the source tree."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
NAME = "kforth.exe" if os.name == "nt" else "kforth"


class Installer(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="kforth test ")
        self.addCleanup(tmp.cleanup)
        self.work = Path(tmp.name)
        self.prefix = self.work / "my tools"
        self.exe = self.prefix / "bin" / NAME

    def run_tool(self, *args, error=None, path="", stdin=None):
        result = subprocess.run(args, cwd=self.work, input=stdin, capture_output=True,
                                env=dict(os.environ, PATH=path), text=True, timeout=240)
        if error:
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(error, result.stderr)
            self.assertNotIn("Traceback", result.stderr)
        else:
            self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout.strip()

    def install(self, *args, source=ROOT, **kwargs):
        return self.run_tool(sys.executable, source / "install.py",
                             "--prefix", self.prefix, *args, **kwargs)

    def test_source_and_offline_package(self):
        self.install(error="Cargo")
        self.assertFalse(self.exe.exists())
        self.install("--offline", path=os.environ["PATH"])
        version = self.run_tool(self.exe, "--version")
        self.assertRegex(version, r"^kforth \d+\.\d+\.\d+")
        self.assertEqual(self.run_tool(self.exe, "repl", stdin="3 4 + dup *\n"), "[ 49 ]")
        (self.work / "demo.kf").write_text(": main ( -- i32 ) 6 7 * ;\n")
        self.run_tool(self.exe, "check", "demo.kf")
        self.run_tool(self.exe, "build", "demo.kf", error="could not start Cargo")
        native = self.run_tool(self.exe, "build", "demo.kf", path=os.environ["PATH"])
        self.assertEqual(self.run_tool(native), "42")

        kit = self.work / "package"
        kit.mkdir()
        shutil.copyfile(ROOT / "install.py", kit / "install.py")
        binary = kit / NAME
        binary.write_bytes(b"broken")
        self.install(source=kit, error="failed")
        self.assertEqual(self.run_tool(self.exe, "-V"), version)
        shutil.copyfile(self.exe, binary)
        self.install("--uninstall")
        self.assertFalse(self.exe.exists())
        self.install(source=kit)
        self.install(source=kit)
        self.assertEqual(self.run_tool(self.exe, "-V"), version)
        self.install("--uninstall", source=kit)
        self.assertFalse(self.exe.exists())

    def test_unrelated_file_is_never_overwritten_or_deleted(self):
        self.exe.parent.mkdir(parents=True)
        self.exe.write_bytes(b"another application")
        for args in [(), ("--uninstall",)]:
            self.install(*args, error="refusing")
            self.assertEqual(self.exe.read_bytes(), b"another application")

    @unittest.skipIf(os.name == "nt", "symlink creation needs Windows developer mode")
    def test_dangling_link_is_not_a_free_slot(self):
        self.exe.parent.mkdir(parents=True)
        self.exe.symlink_to(self.work / "missing")
        self.install(error="refusing")
        self.assertTrue(self.exe.is_symlink())


if __name__ == "__main__":
    unittest.main()
