"""Build and test the actual static site on a temporary loopback port."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import subprocess
import sys
from threading import Thread

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]


class Static(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def check_engine(page):
    results = page.evaluate("""async () => {
        const {connect} = await import("./engine.js");
        const a = await connect(), b = await connect();
        return [a.submit('"é" string'), a.submit('& swap drop'), a.submit('& len'),
                b.submit('.s'), a.run(': f ( -- i32 ) 7 ; f'), a.submit('see f'),
                a.submit(' '.repeat(65537)), a.submit('2 *')];
    }""")
    initial, error, read, other, run, see, huge, last = results
    assert initial["stack"] == [{"type": "String", "value": '"é"'}]
    assert error["error"] and "shared borrow" in error["text"]
    assert error["stack"] == initial["stack"]
    assert read["stack"][-1] == {"type": "i32", "value": "2"}
    assert other["stack"] == []
    assert run["text"] == "[ 7 ]" and "f" in [w["name"] for w in run["words"]]
    assert "7 ;" in see["text"]
    assert huge["error"] and last["text"] == "[ 14 ]"
    print("PASS Wasm REPL sessions, UTF-8, atomic errors and dictionary")


def main():
    subprocess.run([sys.executable, "web/build.py"], cwd=ROOT, check=True)
    serve = partial(Static, directory=ROOT / "target" / "playground")
    with ThreadingHTTPServer(("127.0.0.1", 0), serve) as server, sync_playwright() as pw:
        Thread(target=server.serve_forever, daemon=True).start()
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
        try:
            page = browser.new_page()
            page.set_default_timeout(5000)
            page.goto(f"http://127.0.0.1:{server.server_port}/")
            check_engine(page)
        finally:
            browser.close()
            server.shutdown()


if __name__ == "__main__":
    main()
