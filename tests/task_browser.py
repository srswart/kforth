"""Exercise real Web Workers in the self-contained, offline playground."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

PROGRAM = """: sq ( i32 -- i32 ) dup * ;
3 variable cell-x
cell-x @ 1+ cell-x ! 65 emit
10 ' sq spawn 20 ' sq spawn join swap join +"""


def check_workers(browser):
    page = browser.new_page(offline=True, viewport={"width": 320, "height": 680})
    page.set_default_timeout(6000)
    page.evaluate("""() => {
        const Real = Worker;
        window.held = []; window.results = [];
        window.active = 0;
        window.Worker = class {
            constructor(url) {
                this.worker = new Real(url);
                ++active;
                this.worker.onmessage = e => { results.push(e.data.value); held.push(() => this.onmessage(e)); };
                this.worker.onerror = e => this.onerror(e);
            }
            postMessage(m) { this.worker.postMessage(m); }
            terminate() { --active; this.worker.terminate(); }
        };
    }""")
    page.set_content(Path("target/kforth.html").read_text())
    page.wait_for_selector('#status[data-state="ready"]')
    page.locator("#source").fill(PROGRAM)
    page.locator("#run").click()
    page.wait_for_function("held.length === 2")
    assert page.evaluate("results.map(r => r[2]).sort((a,b) => a-b)") == [100, 400]
    page.locator("#search").fill("dup")
    assert page.locator("#words summary").count() > 0
    assert page.locator("#depth").inner_text() == "0"
    page.evaluate("held.pop()(); held.pop()()")
    page.wait_for_function("document.querySelector('#depth').textContent === '1'")
    assert page.locator("#stack .value").inner_text() == "500"
    assert page.locator("#log .output").all_inner_texts() == ["A"]
    page.locator("#command").fill("cell-x @")
    page.locator("#command").press("Enter")
    assert page.locator("#stack .value").all_inner_texts() == ["4", "500"]
    page.locator("#command").fill("4 ' sq spawn join")
    page.locator("#command").press("Enter")
    page.wait_for_function("held.length === 1")
    page.locator("#reset").click()
    page.evaluate("held.pop()()")
    assert page.evaluate("active") == 0
    assert page.locator("#depth").inner_text() == "0"
    # Load the portable example, then reuse its dictionary.
    # A worker result can fill a channel slot. Deliver replies in reverse order.
    page.locator("#examples").click()
    page.get_by_role("button", name="Tasks and channels", exact=True).click()
    page.locator("#run").click()
    assert page.locator("#source").evaluate("e => e.scrollWidth <= e.clientWidth")
    for expression, expected in [(None, "500"), ("ordered", "-300"), ("sizes", "34")]:
        if expression:
            page.locator("#command").fill(expression)
            page.locator("#command").press("Enter")
        count = 1 if expression == "sizes" else 2
        page.wait_for_function(f"held.length === {count}")
        assert page.evaluate("results.slice(-" + str(count) + ").every(Boolean)")
        page.evaluate("while (held.length) held.pop()()")
        page.wait_for_function("v => document.querySelector('#stack .value')?.textContent === v", arg=expected)
        assert page.evaluate("active") == 0
    page.locator("#reset").click()
    page.locator("#source").fill(PROGRAM)
    # Force a child failure with the other worker still held. Failure must
    # revoke its sibling before timeout, even if that stale reply arrives.
    page.locator("#source").fill(": fail ( i32 -- i32 ) 0 / ; : sq ( i32 -- i32 ) dup * ; "
                                 "3 ' sq spawn 1 ' fail spawn join swap join +")
    page.locator("#run").click()
    page.wait_for_function("held.length === 2")
    page.evaluate("held.splice(results.slice(-2).indexOf(null),1)[0]()")
    page.wait_for_function("active === 0", timeout=2500)
    page.locator("#log .error").last.filter(has_text="division by zero").wait_for()
    page.evaluate("held.pop()()")
    assert page.locator("#depth").inner_text() == "0"
    page.locator("#source").fill(PROGRAM)
    for unavailable in ["class { constructor() { throw Error('blocked') } }", "undefined"]:
        page.evaluate(f"() => {{ window.Worker = {unavailable} }}")
        page.locator("#run").click()
        page.wait_for_function("document.querySelector('#depth').textContent === '1'")
        assert page.locator("#stack .value").inner_text() == "500"
        page.locator("#reset").click()
    page.locator("#examples").click()
    page.get_by_role("button", name="Tasks and channels", exact=True).click()
    page.locator("#run").click()
    assert page.locator("#stack .value").inner_text() == "500"
    page.close()
    print("PASS offline workers, suspended UI, single commit, reset, startup failure and fallback")


if __name__ == "__main__":
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
        check_workers(browser)
        browser.close()
