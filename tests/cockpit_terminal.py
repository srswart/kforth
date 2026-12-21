"""Drive the native cockpit in a POSIX pseudo-terminal, using a disposable project."""
import argparse
import fcntl
import os
from pathlib import Path
import pty
import select
import shutil
import signal
import struct
import tempfile
import termios
import time

DEMO = Path(__file__).resolve().parents[1] / "docs/learning/cockpit-bowling"


def exercise(binary, project):
    pid, fd = pty.fork()
    if pid == 0:
        os.environ["TERM"] = "xterm-256color"
        os.execv(binary, [binary, "cockpit", "--project", str(project)])
    pending = bytearray()

    def resize(columns):
        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 35, columns, 0, 0))

    def expect(text):
        needle = text.encode()
        deadline = time.monotonic() + 8
        while needle not in pending:
            if not select.select([fd], [], [], max(0, deadline - time.monotonic()))[0]:
                raise AssertionError(f"missing {text!r}; screen ended {pending[-1400:]!r}")
            pending.extend(os.read(fd, 65536))
        del pending[:pending.index(needle) + len(needle)]

    def send(keys):
        os.write(fd, keys.encode())

    try:
        resize(120)
        expect("SAVED ACTIVE")
        send("\t")
        expect("pending goal")
        send("\t\t/roll\r")
        expect("roll   ( i32 -- i32 )")
        send("e4 after-seven down @ => [ -2, 7 ]\r")
        expect("Saved   [ -2, 7 ]  PASS")
        send("p\x1b[200~dup 0< over 10 > or if drop -2 else down @ + down ! 0 then\x1b[201~\r")
        expect("Proposed   [ 0, 11 ]  FAIL")
        send("]")
        expect("Before 2/")
        send("d")
        expect("Proposal discarded")
        send("p0 + dup 0< over standing > or if drop -2 else down @ + down ! 0 then\ra")
        expect("SESSION TRIAL")
        send("s\r")
        expect("Saved and reopened")
        assert "0 + dup" in (project / "main.kf").read_text()
        resize(46)
        send("?")
        expect("Browse words")
        send("?")
        expect("Active declaration")
        send("q")
        expect("\x1b[?1049l")
        _, status = os.waitpid(pid, 0)
        pid = None
        assert os.waitstatus_to_exitcode(status) == 0
    finally:
        if pid is not None:
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
        os.close(fd)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    with tempfile.TemporaryDirectory() as directory:
        project = Path(directory) / "bowling"
        shutil.copytree(DEMO, project)
        exercise(str(parser.parse_args().binary.resolve()), project)
    print("PASS terminal search, filters, isolated comparison, stepping, trial, save, resize and exit")
