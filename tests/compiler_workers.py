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
    # Fail closed. The REPL can still run even on a host that blocks workers.
    page.evaluate("window.Worker = undefined")
    page.click("#compile")
    assert "worker" in state("error").lower()
    submit("3 4 +")
    assert stack.inner_text() == "7"
    page.evaluate("window.Worker = class {constructor(){throw Error('blocked')}}")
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
