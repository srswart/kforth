"""Lesson 100. Run with python3 -B examples/navigation.py [path/to/kforth]."""

import json
from pathlib import Path
import subprocess
import sys

from lsp import receive, send

HERE = Path(__file__).resolve().parent
APP = "file:///combined.kf"


def replay(server):
    serial = 0

    def message(method, params, request=False):
        nonlocal serial
        body = {"jsonrpc": "2.0", "method": method, "params": params}
        if request:
            serial += 1
            body["id"] = serial
        send(server, json.dumps(body, ensure_ascii=False).encode())
        if request:
            reply = receive(server)
            assert reply["id"] == serial and "result" in reply, reply
            return reply["result"]

    def open_file(uri, source):
        message("textDocument/didOpen", {"textDocument": {
            "uri": uri, "languageId": "kforth", "version": 1, "text": source}})

    def lookup(method, uri, line, character):
        return message("textDocument/" + method, {
            "textDocument": {"uri": uri},
            "position": {"line": line, "character": character}}, request=True)

    sources = {"file:///" + name: (HERE / "library" / name).read_text(encoding="utf-8")
               for name in ("triple.kf", "base.kf", "double.kf")}
    message("initialize", {"processId": None, "rootUri": None, "capabilities": {},
                          "initializationOptions": {"sources": sources,
                          "libraries": {APP: list(sources)}, "pullDiagnostics": True}}, request=True)
    message("initialized", {})
    open_file(APP, (HERE / "library/combined.kf").read_text(encoding="utf-8"))
    for line, module in [(5, "Double"), (6, "Triple")]:
        target = lookup("definition", APP, line, 15)
        hover = lookup("hover", APP, line, 15)["contents"]["value"]
        assert target["uri"] == f"file:///{module.lower()}.kf"
        assert hover.startswith(module + "::scale ( i32 -- i32 )")
        print(hover.splitlines()[0], "→", target["uri"], target["range"]["start"])

    generic = "file:///generics.kf"
    open_file(generic, (HERE / "generics.kf").read_text(encoding="utf-8"))
    for line, column, expected in [(4, 5, "copyable"), (5, 25, "move-only"), (6, 18, "shared borrow")]:
        hover = lookup("hover", generic, line, column)["contents"]["value"]
        assert expected in hover, hover
        print(" · ".join(hover.splitlines()))

    # Edit only the in-memory copy. UTF-16 counts the crab as two units.
    text = 'use: Double\r\n: app ( -- ) "🦀" drop Double::sc'
    message("textDocument/didChange", {"textDocument": {"uri": APP, "version": 2},
                                      "contentChanges": [{"text": text}]})
    end = len(text.splitlines()[1].encode("utf-16-le")) // 2
    item, = lookup("completion", APP, 1, end)
    edit = item["textEdit"]
    assert edit["newText"] == "Double::scale"
    print("Replace", edit["range"], "with", edit["newText"])
    message("shutdown", None, request=True)
    message("exit", None)
    assert server.wait(timeout=5) == 0


if __name__ == "__main__":
    command = sys.argv[1] if len(sys.argv) > 1 else "kforth"
    with subprocess.Popen([command, "lsp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
        try:
            replay(proc)
        finally:
            if proc.poll() is None:
                proc.kill()
