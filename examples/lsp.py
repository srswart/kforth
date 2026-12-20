"""Replay Lesson 99 over real pipes. Pass the kforth executable as an optional argument."""

import json
from pathlib import Path
import subprocess
import sys

SESSION = Path(__file__).resolve().parents[1] / "tests/fixtures/lsp-loan.jsonl"


def send(server, body):
    # The file contains JSON messages. An LSP connection needs byte lengths too.
    header = f"Content-Length: {len(body)}\r\n\r\n".encode("ascii")
    server.stdin.write(header + body)
    server.stdin.flush()


def receive(server):
    stream = server.stdout
    header = stream.readline()
    if not header.startswith(b"Content-Length: ") or stream.readline() != b"\r\n":
        raise ValueError(f"Expected a kforth frame, got {header!r}")
    size = int(header.split(b":")[1])
    return json.loads(stream.read(size))


def replay(server):
    for body in SESSION.read_bytes().splitlines():
        request = json.loads(body)
        method = request["method"]
        print(f"Sending {method} ({len(body)} bytes)")
        send(server, body)
        if method in ("initialized", "exit"):
            continue
        reply = receive(server)
        if "id" in request:
            assert reply["id"] == request["id"] and "result" in reply, reply
            if method == "initialize":
                print("Editor units", reply["result"]["capabilities"]["positionEncoding"])
            continue
        assert reply["method"] == "textDocument/publishDiagnostics"
        params = reply["params"]
        errors = params["diagnostics"]
        print(f"Version {params['version']} returned {len(errors)} {'diagnostic' if len(errors) == 1 else 'diagnostics'}")
        if method == "textDocument/didOpen":
            error, = errors
            note, = error["relatedInformation"]
            print(error["message"], error["range"])
            print(note["message"], note["location"]["range"])
        else:
            assert params["version"] == 2 and not errors
    assert server.wait(timeout=5) == 0
    assert server.stdout.read() == b""


if __name__ == "__main__":
    command = sys.argv[1] if len(sys.argv) > 1 else "kforth"
    with subprocess.Popen([command, "lsp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
        try:
            replay(proc)
        finally:
            if proc.poll() is None:
                proc.kill()
