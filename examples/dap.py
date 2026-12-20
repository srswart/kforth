"""Replay Lesson 102 with Python's standard library and an optional kforth binary."""

import json
from pathlib import Path
import subprocess
import sys

from lsp import receive, send  # Only the byte framing is shared.


def replay(server):
    seq = 0

    def request(command, ok=True, **args):
        nonlocal seq
        seq += 1
        message = dict(seq=seq, type="request", command=command, arguments=args)
        send(server, json.dumps(message).encode())
        reply = receive(server)
        assert reply["type"] == "response" and reply["request_seq"] == seq, reply
        assert reply["command"] == command and reply["success"] is ok, reply
        return reply["body"] if ok else reply["message"]

    def event(name):
        msg = receive(server)
        assert msg.get("event") == name, msg
        return msg["body"]

    def resume(command):
        request(command, threadId=1)
        event("continued")

    def top():
        frame = request("stackTrace", threadId=1)["stackFrames"][0]
        scopes = request("scopes", frameId=frame["id"])["scopes"]
        data = next(s for s in scopes if s["name"] == "Data stack")
        ref = data["variablesReference"]
        rows = request("variables", variablesReference=ref)["variables"]
        return frame, ref, rows[0]["value"]

    path = str(Path(__file__).with_name("guard.kf").resolve())
    request("initialize", adapterID="kforth")
    request("launch", program=path)
    event("initialized")
    points = request("setBreakpoints", source={"path": path},
                     breakpoints=[{"line": 1}, {"line": 3}])["breakpoints"]
    assert not points[0]["verified"] and points[1]["verified"]
    print("Line 1 is a comment. Line 3 is executable.")
    request("configurationDone")
    for arg in ["0", "4", "-5"]:
        assert event("stopped")["reason"] == "breakpoint"
        frame, ref, value = top()
        assert frame["name"] == "share" and frame["line"] == 3 and value == arg
        print(f"share at line 3 with {value} (reference {ref})")
        if arg == "0":
            first = ref
            resume("stepOut")
            assert event("stopped")["reason"] == "step"
            caller, _, result = top()
            assert caller["name"] == "main" and result == "0"
            print("Back in main with 0")
        elif arg == "4":
            reason = request("variables", ok=False, variablesReference=first)
            print(f"Reference {first} rejected ({reason})")
        resume("continue")
    stack = event("output")["output"].strip()
    assert stack == "[ 5 ]"
    print("Result", stack)
    assert event("exited")["exitCode"] == 0
    event("terminated")
    request("disconnect")
    assert server.wait(timeout=5) == 0 and server.stdout.read() == b""


if __name__ == "__main__":
    command = sys.argv[1] if len(sys.argv) > 1 else "kforth"
    with subprocess.Popen([command, "dap"], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
        try:
            replay(proc)
        finally:
            if proc.poll() is None:
                proc.kill()
