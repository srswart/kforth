"""Exercise install.py in a disposable prefix, outside the source tree."""
import hashlib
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
        project = ROOT / "examples/library"
        self.run_tool(self.exe, "check", "--project", project)
        self.run_tool(self.exe, "project", "bundle", project, "offline.kfb")
        self.assertEqual(self.run_tool(self.exe, "repl", "--bundle", "offline.kfb",
                                       "--lock", project / "kforth.lock", stdin="main\n"), "[ 20 ]")
        self.assertTrue(self.run_tool(self.exe, "repl", "--stdlib", "numeric",
                                      stdin="use: Numeric\n11 0 10 clamp\n").endswith("[ 10 ]"))
        self.assertTrue(self.run_tool(self.exe, "repl", "--stdlib", "text", "--stdlib", "bytes",
                                      stdin='use: Text use: Bytes\n"abc" string 2 prefix PrefixResult.part & len nip '
                                            '1 buffer 1 0 slice CopyResult.* 2drop\n').endswith("[ 2 ]"))
        self.assertTrue(self.run_tool(self.exe, "repl", "--stdlib", "sequences",
                                      stdin="use: Sequences\n3 7 int-pair &mut Ints.pop nip\n").endswith("[ 7 ]"))
        self.assertTrue(self.run_tool(self.exe, "repl", "--stdlib", "maps",
                                      stdin='use: Maps\n"A" string 0 one-entry & "A" string IntMap.has? nip\n'
                                      ).endswith("[ -1 ]"))
        self.assertTrue(self.run_tool(self.exe, "repl", "--stdlib", "sequences", "--stdlib", "maps",
                                      stdin='use: Sequences use: Maps\n3 7 int-pair sum\n'
                                            '1 IntMap "x" string tally & "x" string IntMap.get nip\n'
                                      ).endswith("[ 10, 1 ]"))
        (self.work / "double.kf").write_text("export : twice ( i32 -- i32 ) 2 * ;\n")
        wasm = self.run_tool(self.exe, "build", "double.kf", "--target", "wasm-direct")
        self.assertTrue(Path(wasm).read_bytes().startswith(b"\x00asm"))
        original = self.exe.read_bytes()
        self.exe.write_bytes(b"replaced by another program")
        self.install("--uninstall", source=kit, error="refusing")
        self.install(source=kit, error="refusing")
        self.assertEqual(self.exe.read_bytes(), b"replaced by another program")
        self.exe.write_bytes(original)
        self.install("--uninstall", source=kit)
        self.assertFalse(self.exe.exists())

    def test_zed_install_and_second_clients(self):
        report = self.install("--offline", "--zed", path=os.environ["PATH"])
        self.assertIn(str(ROOT / "editors" / "zed"), report)
        for script, expected in [("lsp", "Version 2 returned 0"),
                                 ("navigation", "triple.kf"), ("dap", "Result [ 5 ]")]:
            output = self.run_tool(sys.executable, "-B", ROOT / "examples" / f"{script}.py", self.exe)
            self.assertIn(expected, output)
        self.install("--uninstall")
        self.assertFalse(self.exe.exists())

    @unittest.skipIf(os.name == "nt", "POSIX executable fixture")
    def test_zed_rejects_an_older_binary_before_replacement(self):
        kit = self.work / "kit"
        kit.mkdir()
        shutil.copy(ROOT / "install.py", kit)
        (kit / "editors/zed").mkdir(parents=True)
        (kit / "editors/zed/extension.toml").touch()
        candidate = kit / NAME
        candidate.write_text('#!/bin/sh\ncase "$1" in\n'
                             '  --version) echo "kforth 0.12.0" ;;\n'
                             '  repl) echo "[ 49 ]" ;;\n'
                             '  --help) echo "kforth lsp [--stdio]" ;;\nesac\n')
        candidate.chmod(0o755)
        self.install("--zed", source=kit, error="dap")
        self.assertFalse(self.exe.exists())

    def test_update_and_removal_preserve_other_files(self):
        self.exe.parent.mkdir(parents=True)
        other = self.exe.parent / "keep me"
        other.write_text("another tool")
        self.exe.write_bytes(b"old version")
        receipt = self.exe.parent / ".kforth.sha256"
        receipt.write_text(hashlib.sha256(b"old version").hexdigest())
        self.install("--offline", path=os.environ["PATH"])
        self.run_tool(self.exe, "--version")
        self.install("--uninstall")
        self.install("--uninstall")
        self.assertEqual(list(self.exe.parent.iterdir()), [other])

    @unittest.skipUnless(sys.platform in ("darwin", "linux"), "POSIX upgrade recovery")
    def test_interrupted_publication_recovers_either_owned_identity(self):
        old = b"previous installation"
        new = b"next installation"
        self.exe.parent.mkdir(parents=True)
        receipt = self.exe.with_name(".kforth.sha256")
        intent = f"kforth-pending\n{hashlib.sha256(old).hexdigest()}\n{hashlib.sha256(new).hexdigest()}\n"
        for contents in (old, new):
            self.exe.write_bytes(contents)
            receipt.write_text(intent)
            self.install("--uninstall")
            self.assertFalse(self.exe.exists() or receipt.exists())
        self.exe.write_bytes(b"unrelated")
        receipt.write_text(intent)
        self.install("--uninstall", error="refusing")
        self.assertEqual(self.exe.read_bytes(), b"unrelated")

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
