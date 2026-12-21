"""Real, disposable browser compiler workers in the offline playground."""
import os
from pathlib import Path
import subprocess
import sys

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def check_compiler_workers(browser):
    page = browser.new_page(offline=True, viewport={"width": 360, "height": 800}, has_touch=True)
    page.set_default_timeout(6000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)[:160]))
    # Keep real worker execution. Hold a reply and save its original callback
    # so we can deliver it even after the parent has terminated its worker.
    page.evaluate("""() => {
      const Real = Worker, create = URL.createObjectURL, revoke = URL.revokeObjectURL;
      window.urls = new Set();
      URL.createObjectURL = blob => {const url = create(blob); urls.add(url); return url};
      URL.revokeObjectURL = url => {urls.delete(url); revoke(url)};
      window.active = 0; window.sent = []; window.delayed = []; window.hold = false;
      window.Worker = class {
        constructor(url) {
          this.real = new Real(url);
          ++active;
          this.real.onerror = e => this.onerror(e);
          this.real.onmessage = e => {
            const deliver = this.onmessage;
            if (hold) delayed.push(() => deliver(e));
            else deliver(e);
          };
        }
        postMessage(m, transfer) {
          sent.push([m.kind, m.id]);
          this.real.postMessage(m, transfer);
        }
        terminate() { --active; this.real.terminate() }
      };
    }""")
    start = "engine = await connect(controls.available);"
    html = (ROOT / "target/kforth.html").read_text()
    page.set_content(html.replace(start, start + """
      window.jobs = engine.isolated;
      window.artifact = () => compiler.current;
      engine.compile = () => {throw Error("main thread fallback")};
    """))
    page.wait_for_selector('#status[data-state="ready"]')
    assert page.evaluate("!!window.jobs"), "missing isolated compiler"
    panel = page.locator("#build")
    stack = page.locator("#stack .value")

    def state(name, timeout=6000):
        page.wait_for_selector(f'#build[data-state="{name}"]', timeout=timeout)
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        if name not in ("calling", "pending"):
            assert page.evaluate("active === 0 && urls.size === 0")
        return panel.inner_text()

    def submit(text):
        page.fill("#command", text)
        page.press("#command", "Enter")

    def call(name):
        page.locator(f'#build [data-export="{name}"]').tap()

    submit("9")
    page.click("#examples")
    page.get_by_role("button", name="Worker isolation", exact=True).click()
    # Stop in the launch task, before the worker can deliver any result.
    assert page.evaluate("""() => {
        document.querySelector("#compile").click();
        if (active !== 1) return false;
        document.querySelector("#stop-build").click();
        return active === 0;
    }""")
    state("stopped")
    page.evaluate("hold = true")
    page.click("#compile")
    page.wait_for_function("delayed.length === 1")
    state("pending")
    page.click("#stop-build")
    state("stopped")
    assert page.evaluate("artifact() === null && sent[0][0] === 'compile'")
    page.evaluate("hold = false")
    page.click("#compile")
    state("ready")
    call("spin")
    state("calling")
    page.evaluate("delayed.pop()()")
    submit("1 +")
    assert stack.inner_text() == "10"
    assert page.evaluate("active === 1 && sent.at(-1)[0] === 'invoke'")
    page.locator("#stop-build").press("Enter")
    state("stopped")
    for _ in range(2):
        call("tick")
        state("called")
        assert page.inner_text("#call-output") == "A" and page.inner_text("#call-value") == "1"
    call("risky")
    assert "trap" in state("error").lower()
    assert not page.locator("#call-output, #call-value").count()
    call("tick")
    state("called")
    assert page.inner_text("#call-value") == "1"
    call("spin")
    state("calling")
    assert "timed out" in state("timeout", timeout=12000)
    assert stack.inner_text() == "10"
    call("spin")
    state("calling")
    page.click("#reset-build")
    assert panel.is_hidden() and stack.inner_text() == "10"
    assert page.evaluate("active === 0 && !urls.size && !artifact()")
    print("PASS real loop, Stop, responsive console, fresh globals, trap, timeout and Reset build")

    page.click("#compile")
    state("ready")
    page.evaluate("hold = true")
    call("tick")
    page.wait_for_function("delayed.length === 1")
    page.fill("#source", "export : answer ( -- i32 ) 42 ;")
    state("changed")
    page.evaluate("hold = false")
    page.click("#compile")
    state("ready")
    call("answer")
    state("called")
    page.evaluate("delayed.pop()()")
    assert page.inner_text("#call-value") == "42" and not page.locator("#call-output").count()
    page.evaluate("hold = true")
    page.click("#compile")
    page.wait_for_function("delayed.length === 1")
    page.click("#reset")
    page.evaluate("delayed.pop()()")
    assert page.evaluate("!active && !urls.size && !artifact()")
    assert panel.is_hidden() and not stack.count()
    assert page.evaluate("new Set(sent.map(x => x[1])).size === sent.length")
    page.evaluate("hold = false")
    page.evaluate("""async () => {
      function check(ok) { if (!ok) throw Error("unexpected worker result"); }
      async function refused(promise) {
        try { await promise; } catch { return; }
        throw Error("expected rejection");
      }
      const source = "export : zero ( -- i32 ) 0 ; export : silent ( -- ) ; " +
        "export : write ( i32 -- ) spaces ; export : sub ( i32 i32 -- i32 ) - ;";
      const p = await jobs.compile(source.padEnd(65536));
      check((await jobs.invoke(p, "write", [8192])).output.length === 8192);
      await refused(jobs.invoke(p, "write", [8193]));
      check((await jobs.invoke(p, "sub", [9, 4])).value === 5);
      check((await jobs.invoke(p, "zero")).value === 0);
      check((await jobs.invoke(p, "silent")).value === null);
      const before = sent.length;
      await refused(jobs.compile(" ".repeat(65537)));
      await refused(jobs.invoke({...p, bytes: new Uint8Array(1048577)}, "zero"));
      await refused(jobs.invoke(p, "__kf_output_ptr"));
      await refused(jobs.invoke(p, "sub", [1, 2147483648]));
      check(sent.length === before && active === 0 && urls.size === 0);
    }""")
    print("PASS worker source, module and output limits, public dispatch, void and zero")
    assert page.locator("#test").count() == 1, "Test action missing"
    submit("12")
    editor = page.locator("#source")
    editor.fill("law: bad ( v i32 -- i32 ) assume{ v 0> } v 1 < ;")
    page.locator("#test").press("Enter")
    assert "reduced [1]" in state("failed")
    page.locator("#build [data-site=location]").press("Enter")
    assert editor.evaluate("e => e.value.slice(e.selectionStart,e.selectionEnd)") == "bad"
    page.fill("#seed", "18446744073709551615")
    page.click("#replay")
    assert "18446744073709551615" in state("failed")
    page.click("#copy-seed")
    assert page.locator("#copy-seed").inner_text() in ("Copied", "Seed selected")
    editor.fill(": guard ( x i32 -- r i32 ) ensures{ r x <> } ; test: t T{ 4 guard -> 4 }T ;")
    page.tap("#test")
    assert "postcondition failed" in state("failed")
    for key, token in [("location", "ensures{"), ("call", "guard")]:
        page.tap(f"#build [data-site={key}]")
        assert editor.evaluate("e => e.value.slice(e.selectionStart,e.selectionEnd)") == token
    page.evaluate("hold = true")
    page.click("#test")
    page.wait_for_function("delayed.length === 1")
    editor.fill("law: always ( v i32 -- i32 ) v v = ;")
    page.evaluate("delayed.pop()(); hold = false")
    state("changed")
    page.click("#test")
    assert "1 passed, 0 failed" in state("passed")
    editor.fill("law: empty ( v i32 -- i32 ) assume{ v drop 0 } 1 ;")
    page.click("#test")
    assert "vacuous" in state("failed") and "256 discarded" in panel.inner_text()
    editor.fill("law: busy ( v i32 -- i32 ) begin 0 until v ;")
    page.evaluate("() => {document.querySelector('#test').click(); document.querySelector('#stop-build').click()}")
    state("stopped")
    assert stack.inner_text() == "12"
    page.click("#reset")
    print("PASS offline tests, seed replay, linked clause and call, edit, cancellation and session isolation")
    assert page.locator("#solve").count() == 1, "Solve action missing"
    editor.fill((ROOT/"examples/goal.kf").read_text())
    page.tap("#solve")
    assert ">r max r> min" in state("solved") and "1 withheld" in panel.inner_text()
    with page.expect_download() as downloaded:
        page.tap("#export-solution")
    lock = downloaded.value.path().read_bytes()
    assert b"kforth-solve 1 sha256" in lock
    page.tap("#run")
    assert stack.inner_text() == "10"
    page.tap("#test")
    assert "4 passed" in state("passed")
    page.tap("#compile")
    state("ready")
    page.evaluate("() => {document.querySelector('#solve').click(); document.querySelector('#stop-build').click()}")
    state("stopped")
    assert page.evaluate("!!artifact()")
    page.evaluate("hold = true")
    page.tap("#solve")
    page.wait_for_function("delayed.length === 1")
    original = editor.input_value()
    editor.fill(original.replace("-> 5", "-> 6"))
    page.evaluate("delayed.pop()(); hold = false")
    state("changed")
    assert page.locator("#export-solution").is_disabled()
    def load_lock():
        page.locator("#solution-file").set_input_files({"name":"kforth.solve.lock","mimeType":"text/plain","buffer":lock})
    load_lock()
    assert "stale" in state("error")
    assert stack.inner_text() == "10"
    editor.fill(original)
    load_lock()
    assert "enumerate" in state("solved")
    page.click("#reset")
    print("PASS offline goal, export, verified import, stale reply and preserved build")
    # Fail closed. The REPL can still run even on a host that blocks workers.
    page.evaluate("window.Worker = undefined")
    page.click("#compile")
    assert "worker" in state("error").lower()
    submit("3 4 +")
    assert stack.inner_text() == "7"
    page.evaluate("() => {window.Worker = class {constructor(){throw Error('blocked')}}}")
    page.click("#compile")
    assert "worker" in state("error").lower()
    assert page.evaluate("!artifact()")
    assert not errors, errors
    page.close()
    print("PASS late invocation, reset during compile, worker unavailability and cleanup")


if __name__ == "__main__":
    subprocess.run([sys.executable, "web/build.py"], cwd=ROOT, check=True)
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
        check_compiler_workers(browser)
        browser.close()
