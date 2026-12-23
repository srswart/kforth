"""Drive the native cockpit in a POSIX pseudo-terminal, using a disposable project."""
import argparse
import fcntl
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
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


class RecordedModel(BaseHTTPRequestHandler):
    def do_POST(self):
        request = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        assert request["model"] == "fixture" and "twice" in str(request["messages"])
        reply = b'{"choices":[{"message":{"content":"dup +"},"finish_reason":"stop"}]}'
        self.send_response(200)
        self.send_header("Content-Length", str(len(reply)))
        self.end_headers()
        self.wfile.write(reply)

    def log_message(self, *args):
        pass


def exercise(binary, project, server):
    endpoint = f"http://127.0.0.1:{server.server_port}/chat"
    (project / "kforth.solve.toml").write_text(
        f'[models.demo]\nprovider="openai"\nendpoint="{endpoint}"\nmodel="fixture"\nkey_env="FIXTURE_KEY"\n'
    )
    pid, fd = pty.fork()
    if pid == 0:
        os.environ["KFORTH_MODEL_TRUST"] = f"openai {endpoint} fixture FIXTURE_KEY"
        os.environ["FIXTURE_KEY"] = "local-fixture"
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
        send("n")
        expect("Plan a word")
        send("twice\ri32 -- i32\rDouble the count.\rdup +\rT{ 3 twice -> 6 }T\r")
        expect("Save planned word?")
        assert "goal: twice " not in (project / "main.kf").read_text()
        send("\r")
        expect("Planned twice")
        send("g")
        expect("Public goal fields")
        send("demo\r")
        expect("Generating twice")
        server.handle_request()
        expect("Model proposal ready for review")
        assert not (project / "kforth.solve.lock").exists()
        send("e3 twice => [ 6 ]\r")
        expect("Proposed   [ 6 ]  PASS")
        send("a:5\rtwice\r")
        expect("[ 10 ]")
        send("0 /\r")
        expect("Rejected")
        send("1+\r")
        expect("[ 11 ]")
        send("\x1b")
        expect("n plan")
        send("s\r")
        expect("Saved and reopened")
        assert '"model":"fixture"' in (project / "kforth.solve.lock").read_text()
        send(":4 twice\r")
        expect("[ 8 ]")
        send("\x1b")
        expect("n plan")
        resize(46)
        send(":dup\r")
        expect("[ 8, 8 ]")
        send("reset\r")
        expect("Fresh project stack and storage")
        send("3 twice\r")
        expect("[ 6 ]")
        send("\x1b")
        expect("n plan")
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
        with HTTPServer(("127.0.0.1", 0), RecordedModel) as server:
            server.timeout = 6
            exercise(str(parser.parse_args().binary.resolve()), project, server)
    print("PASS terminal search, planning, recorded model, live stack, isolated comparison, stepping, trial, save, resize and exit")
