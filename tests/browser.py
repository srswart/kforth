"""Build and test the actual static site on a temporary loopback port."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from threading import Thread

from playwright.sync_api import sync_playwright

from hosts import CASES, build_compiler, run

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


def check_pixels(page):
    result = page.evaluate("""async () => {
        const {connect} = await import("./engine.js");
        const a = await connect(), b = await connect();
        const rgba = new Uint8ClampedArray([10,20,30,40,50,60,70,80]);
        const loaded = a.pushImage(2,1,rgba);
        const saved = a.preview();
        const original = [...saved.rgba];
        saved.rgba[0] = 9;
        rgba[0] = 8;
        const invalid = [[0,1,rgba],[2,2,rgba],[1.5,2,rgba],[2**32+2,1,rgba],
            [1025,1,new Uint8Array(4100)],[2,1,[]]];
        if (!invalid.every(args => a.pushImage(...args).error)) throw Error("invalid import");
        if (a.preview().rgba[0] !== 10 || b.preview()) throw Error("shared pixels");
        a.submit(": foo ( -- )");
        if (!a.pushImage(2,1,rgba).error || !a.inspect().continuing) throw Error("pending");
        a.submit(";");
        a.submit("&mut invert");
        const inverted = [...a.preview().rgba];
        const big = new Uint8Array(4*1024*1024).fill(51);
        if (a.pushImage(1024,1024,big).error || a.preview().rgba.at(-1) !== 51)
            throw Error("large import");
        if (JSON.stringify(a.inspect()).length > 16000) throw Error("pixels in JSON");
        a.submit("drop");
        if (a.preview().rgba[0] !== 245) throw Error("lost old image");
        for (const cmd of ["clear","reset","drop"]) {
            a.run("sample");
            a.submit(cmd);
            if (a.preview() !== null) throw Error("stale image");
        }
        return [loaded.stack, saved.width, saved.height, original, inverted, [...saved.rgba]];
    }""")
    stack, width, height, pixels, inverted, copy = result
    assert stack == [{"type": "Image", "value": "Image(2×1, RGBA8)"}]
    assert (width, height) == (2, 1)
    assert pixels == [10, 20, 30, 40, 50, 60, 70, 80]
    assert inverted == [245, 235, 225, 40, 205, 195, 185, 80]
    assert copy == [9, *pixels[1:]]
    print("PASS binary import, growth, copied previews, alpha and session isolation")


def check_parity(page):
    compiler = build_compiler()
    with tempfile.TemporaryDirectory(prefix="kforth-repl-") as work:
        for name, answer, calls in CASES:
            path = ROOT / name
            source = path.read_text(encoding="utf-8")
            exe = run([compiler, "build", path], work, "native build", timeout=120).decode().strip()
            assert run([exe], work, "native execution") == f"{answer}\n".encode()
            expressions = [" ".join([*map(str, args), word]) for word, args, _ in calls]
            expected = [f"[ {n} ]" for n in [answer, *(n for _, _, n in calls)]]
            command = source + "\nmain\n" + "".join(f"clear\n{expr}\n" for expr in expressions)
            terminal = subprocess.run([compiler, "repl"], cwd=work, input=command, text=True,
                                      capture_output=True, check=True, timeout=10)
            assert not terminal.stderr, terminal.stderr
            actual = [s for s in terminal.stdout.splitlines() if s not in ("ok", "[ ]")]
            assert actual == expected, (name, actual, expected)
            results = page.evaluate("""async ([source, calls]) => {
                const engine = await (await import("./engine.js")).connect();
                const out = [engine.run(source)];
                for (const call of calls) {
                    engine.submit("clear");
                    out.push(engine.submit(call));
                }
                return out.map(reply => reply.text);
            }""", [source, expressions])
            assert results == expected, (name, results, expected)
            print(f"PASS compiled program and both REPLs agree for {name}: {results}")

        for name in ["loan-error", "duplicate-owner", "underflow", "syntax-error"]:
            path = ROOT / "tests" / "fixtures" / f"{name}.kf"
            error = subprocess.run([compiler, "check", path], cwd=work, text=True,
                                   capture_output=True, timeout=10)
            assert error.returncode == 1 and not error.stdout
            source = path.read_text(encoding="utf-8")
            terminal = subprocess.run([compiler, "repl"], input=source, cwd=work, text=True,
                                      capture_output=True, check=True, timeout=10)
            assert terminal.stderr == error.stderr.replace(str(path), "input")
            reply = page.evaluate("""async source => {
                const engine = await (await import("./engine.js")).connect();
                engine.submit("42");
                return engine.run(source);
            }""", source)
            assert reply["error"] and reply["text"] == error.stderr.strip().replace(str(path), "editor")
            assert reply["stack"] == [{"type": "i32", "value": "42"}]
            print(f"PASS compiler, terminal and browser diagnostics for {name}")


def check_playground(page):
    page.wait_for_selector('#status[data-state="ready"]')
    editor = page.locator("#source")
    prompt = page.locator("#command")
    stack = page.locator("#stack")
    assert "square" in editor.input_value()
    page.locator("#run").click()
    assert "49" in stack.inner_text() and "Hello" in stack.inner_text()
    page.locator("#search").fill("square")
    page.locator("#words summary").click()
    assert "dup *" in page.locator("#words").inner_text()
    page.locator("#search").fill("")
    page.locator("#clear").click()
    for command in ["7 square", '"é" string', '& swap drop']:
        prompt.fill(command)
        prompt.press("Enter")
    assert "shared borrow" in page.locator("#log").inner_text()
    assert "49" in stack.inner_text() and "é" in stack.inner_text()
    prompt.press("ArrowUp")
    assert prompt.input_value() == "& swap drop"
    prompt.fill("& len")
    prompt.press("Enter")
    assert page.locator("#stack .value").first.inner_text() == "2"
    editor.fill("1 +")
    editor.press("Control+Enter")
    assert "underflow" in page.locator("#log").inner_text()
    assert "é" in stack.inner_text()
    page.locator("#reset").click()
    assert "empty" in stack.inner_text().lower()
    assert "square" not in page.locator("#words").inner_text()
    for command in [": x ( -- i32 )", "7 ;", "x"]:
        prompt.fill(command)
        prompt.press("Enter")
    assert "7" in stack.inner_text()
    prompt.fill('"<img src=x onerror=alert(1)>" string')
    prompt.press("Enter")
    assert not page.locator("#log img, #stack img").count()
    page.set_viewport_size({"width": 390, "height": 844})
    page.locator("#examples").click()
    page.get_by_role("button", name="Arithmetic").click()
    page.locator("#run").click()
    assert "49" in stack.inner_text()
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.locator("#guide").click()
    assert page.locator("dialog").is_visible()
    page.keyboard.press("Escape")
    print("PASS editor, dictionary, console, history, errors, safe text, reset and mobile")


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
            check_pixels(page)
            check_parity(page)
            check_playground(page)
            # A pristine origin with no base URL, cache or network access.
            page = browser.new_page(offline=True)
            page.set_default_timeout(5000)
            page.set_content((ROOT / "target" / "kforth.html").read_text(encoding="utf-8"))
            page.wait_for_selector('#status[data-state="ready"]')
            page.locator("#upload").set_input_files(ROOT / "examples" / "text.kf")
            page.get_by_text("text.kf", exact=True).wait_for()
            page.locator("#run").click()
            assert page.locator("#stack .value").inner_text() == "4"
            with page.expect_download() as download:
                page.locator("#save").click()
            assert download.value.path().read_text() == (ROOT / "examples" / "text.kf").read_text()
            print("PASS standalone HTML with network disabled and local .kf round trip")
        finally:
            browser.close()
            server.shutdown()


if __name__ == "__main__":
    main()
