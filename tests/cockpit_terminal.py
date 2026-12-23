"""Drive the native cockpit in a POSIX pseudo-terminal, using a disposable project."""
import argparse
import fcntl
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
import pty
import re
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
        assert "twice" in str(request["messages"])
        self.server.models_requested.append(request["model"])
        reply = b'{"choices":[{"message":{"content":"dup +"},"finish_reason":"stop"}]}'
        self.send_response(200)
        self.send_header("Content-Length", str(len(reply)))
        self.end_headers()
        self.wfile.write(reply)

    def log_message(self, *args):
        pass


def exercise(binary, project, server):
    endpoint = f"http://127.0.0.1:{server.server_port}/chat"
    server.models_requested = []
    models = [("alternative", "different-model"), ("demo", "fixture")]
    models.extend((f"b{i}", f"other-{i}") for i in range(5))
    (project / "kforth.solve.toml").write_text("".join(
        f'[models.{name}]\nprovider="openai"\nendpoint="{endpoint}"\n'
        f'model="{model}"\nkey_env="FIXTURE_KEY"\n' for name, model in models
    ))
    pid, fd = pty.fork()
    if pid == 0:
        os.environ["KFORTH_MODEL_TRUST"] = "\n".join(
            f"openai {endpoint} {model} FIXTURE_KEY" for model in ("fixture", "different-model")
        )
        os.environ["FIXTURE_KEY"] = "local-fixture"
        os.environ["TERM"] = "xterm-256color"
        os.execv(binary, [binary, "cockpit", "--project", str(project)])
    pending = bytearray()
    transcript = bytearray()

    def resize(columns, lines=35):
        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", lines, columns, 0, 0))

    def expect(text):
        needle = text.encode()
        deadline = time.monotonic() + 8
        while needle not in pending:
            if not select.select([fd], [], [], max(0, deadline - time.monotonic()))[0]:
                raise AssertionError(f"missing {text!r}; screen ended {pending[-1400:]!r}")
            chunk = os.read(fd, 65536)
            pending.extend(chunk)
            transcript.extend(chunk)
        del pending[:pending.index(needle) + len(needle)]

    def send(keys):
        os.write(fd, keys.encode())

    def mouse(button, column, line, released=False):
        # Xterm SGR positions start at one.
        send(f"\x1b[<{button};{column};{line}{'m' if released else 'M'}")

    def words_border(divider):
        title = " ▸ Words "
        expect("╭" + title + "─" * (divider - 1 - len(title)) + "╮")

    try:
        resize(120)
        expect("SAVED ACTIVE")
        # Give the vocabulary and help more lines than the viewport.
        resize(120, 16)
        send(" ")  # wake the event loop if SIGWINCH arrived during startup
        expect("\x1b[16;1H\x1b[7m SAVED ACTIVE")
        send("\t\t")
        expect("all words")
        mouse(65, 5, 6)
        expect("Words 4–13/")
        send("\x1b[6~")
        expect("Words 14–23/")
        mouse(0, 33, 7)
        mouse(32, 45, 7)
        mouse(0, 45, 7, released=True)
        words_border(44)
        send("\x1b[1;3D")
        words_border(41)
        send("?")
        expect("Inspector 1–10/")
        mouse(65, 54, 6)
        expect("Inspector 4–13/")
        mouse(65, 5, 6)
        send("?\x1b[17~\x1b[17~")  # close help, F6 twice to Words
        expect("Words 17–26/")
        # Click a visible word, then display its declaration in the inspector.
        mouse(0, 7, 3)
        send("\r")
        expect("Inspector 1–")
        send(":1 2 3 4 5 6 7 8 9 10 11 12\r")
        expect("Console 1–10/")
        mouse(0, 87, 7)
        mouse(32, 93, 7)
        mouse(0, 93, 7, released=True)
        expect("┬ ▸ Console " + "─" * 15 + "╮")
        send("\x1b[1;3C")
        expect("┬ ▸ Console " + "─" * 12 + "╮")
        mouse(0, 96, 7)
        mouse(32, 87, 7)
        mouse(0, 87, 7, released=True)
        mouse(65, 112, 6)
        expect("Console 4–13/")
        send("\x1b[5~")
        expect("Console 1–10/")
        send("reset\r\x1b")
        expect("n plan")
        # Return to project filter and use the original wide layout.
        send("\t")
        mouse(0, 42, 7)
        mouse(32, 33, 7)
        mouse(0, 33, 7, released=True)
        words_border(32)
        resize(120)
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
        send("twice\t")
        expect("Before -- after")
        send("\x1b[B\t")
        expect("Intent")
        send("Double the count.\t")
        expect("Optional. Leave blank")
        send("dup +\t")
        expect("inputs -> expected stack")
        send("3 -> six\t")
        expect("Use whole numbers")
        send("\x153 -> 6 | 0 -> 0")
        expect("T{ 3 twice -> 6 }T T{ 0 twice -> 0 }T")
        send("\x1b[Z")
        expect("dup +▏")
        send("\t")
        expect("3 -> 6 | 0 -> 0▏")
        send("\t")
        expect("Plan only")
        expect("different-model")
        send("\x1b[A")  # wrap from Plan only to the last profile
        expect("▸ demo   fixture")
        send("\t")
        expect("Save planned word?")
        expect("goal: twice ( i32 -- i32 )")
        send("\x1b[Z")
        expect("demo▏")
        send("\r")
        expect("Save planned word?")
        assert "goal: twice " not in (project / "main.kf").read_text()
        send("\r")
        expect("Public goal fields")
        assert "T{ 3 twice -> 6 }T T{ 0 twice -> 0 }T" in (project / "main.kf").read_text()
        assert not select.select([server], [], [], 0)[0]
        send("\x1b")
        expect("Choose a model")
        send("\x1b")
        expect("n plan   g generate")
        resize(44, 12)
        send("g")
        expect("Choose a model")
        send("\x1b[B")  # wrap from demo to first profile
        expect("▸ alternative   different-model")
        mouse(65, 10, 6)
        expect("  demo   fixture")
        mouse(0, 10, 8)  # fourth visible profile, after scrolling three rows
        expect("▸ demo   fixture")
        assert not select.select([server], [], [], 0)[0]
        send("\r")
        expect("Public goal fields")
        send("\x1b[6~")
        mouse(0, 8, 3)  # pinned Change model control survives scrolling the request
        expect("Choose a model")
        expect("▸ demo   fixture")
        send("\r")
        expect("Public goal fields")
        resize(120)
        send("\r")
        expect("Generating twice")
        server.handle_request()
        expect("Model proposal ready for review")
        assert not (project / "kforth.solve.lock").exists()
        send("e")
        expect("3 twice => [ 6 ]▏")
        send("\r")
        expect("Proposed   [ 6 ]  PASS")
        send("e\x153 twice => [ 9 ]\r")
        expect("Proposed   [ 6 ]  FAIL")
        send("d")
        expect("Proposal discarded")
        send("g")
        expect("Choose a model")
        send("\x1b[B")
        expect("▸ alternative   different-model")
        send("\r")
        expect("Public goal fields")
        send("\r")
        expect("Generating twice · d cancels")
        server.handle_request()
        expect("Model proposal ready for review")
        assert server.models_requested == ["fixture", "different-model"]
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
        assert '"model":"different-model"' in (project / "kforth.solve.lock").read_text()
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
        # Planning stays available in a small terminal without a model configuration.
        profiles = (project / "kforth.solve.toml").read_text()
        (project / "kforth.solve.toml").unlink()
        send("nthree\t-- i32\tPush three.\t\tT{ three -> 3 }T\t")
        expect("kforth.solve.toml")
        send("\t")
        expect("Save planned word?")
        send("\r")
        expect("Planned three")
        assert "T{ three -> 3 }T" in (project / "main.kf").read_text()
        send("g")
        expect("No model profiles")
        expect("kforth.solve.toml")
        send("\r")
        expect("No model profiles")
        send("\x1bOQ")  # F2 from the empty profile picker
        expect("Set up project models")
        send("openai\r")
        expect("Exact model ID")
        send("\x15fixture-id\r")
        expect("Project profile name")
        send("\x15my-chat\r")
        expect("Save these model profiles?")
        assert not (project / "kforth.solve.toml").exists()
        send("yes\r")
        expect("Model setup complete")
        send("\r")
        expect("▸ my-chat   fixture-id")
        assert 'model = "fixture-id"' in (project / "kforth.solve.toml").read_text()
        (project / "kforth.solve.toml").write_text(profiles)
        send("\x12")
        expect("▸ alternative   different-model")
        send("\r")
        expect("Public goal fields")
        send("\t")
        expect("Choose a model")
        send("\x1b")
        expect("n plan")
        assert not select.select([server], [], [], 0)[0]
        send("q")
        expect("\x1b[?1000l")
        expect("\x1b[?1049l")
        _, status = os.waitpid(pid, 0)
        pid = None
        assert os.waitstatus_to_exitcode(status) == 0
        # Text, borders and focus use the terminal's own foreground/background pair.
        styles = set(re.findall(rb"\x1b\[([0-9;]*)m", transcript))
        assert b"7" in styles and b"1" in styles
        assert styles <= {b"", b"0", b"1", b"7", b"39", b"49"}, styles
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
    print("PASS theme-native styles, panel navigation, guided planning, profile selection, example comparison, live stack and offline planning")
