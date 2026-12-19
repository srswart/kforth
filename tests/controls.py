"""Real user input against the self-contained, offline Wasm playground."""
import os
from pathlib import Path
from playwright.sync_api import expect, sync_playwright


def playground(browser, touch=False):
    page = browser.new_page(offline=True, has_touch=touch, is_mobile=touch,
                            viewport={"width": 320 if touch else 1200, "height": 800})
    page.set_default_timeout(6000)
    page.set_content(Path("target/kforth.html").read_text())
    page.wait_for_selector('#status[data-state="ready"]')
    return page


def run(page, code):
    page.locator("#source").fill(code)
    page.locator("#run").click()


def example(page, name):
    page.locator("#examples").click()
    page.get_by_role("button", name=name, exact=True).click()
    page.locator("#run").click()


def check_controls(browser):
    page = playground(browser)
    button, label = page.locator("#ui-button"), page.locator("#ui-label")
    example(page, "Click counter")
    expect(label).to_have_text("0")
    page.evaluate("() => { const b = document.querySelector('#ui-button'); b.click(); b.click(); }")
    expect(label).to_have_text("2")
    expect(page.locator("#storage strong")).to_have_text("2")
    page.locator("#reset").click()
    expect(button).to_be_hidden()
    page.locator("#run").click()
    button.click()
    expect(label).to_have_text("1")
    expect(page.locator("#storage strong")).to_have_text("1")
    run(page, ": bad ( i32 -- i32 ) ; ui-button ' bad on-click")
    expect(page.locator("#log .error").last).to_contain_text("( i32 -- )")
    button.click()
    expect(label).to_have_text("2")
    run(page, """4 variable n
        : step ( i32 -- ) n @ + dup n ! dup ui-label text! 65 emit 0 / drop ;
        ui-button ' step on-click 4 ui-label text!""")
    button.click()
    expect(page.locator("#log .error").last).to_contain_text("division by zero")
    expect(label).to_have_text("4")
    expect(page.locator("#storage strong")).to_have_text("4")
    assert page.locator("#log .output").count() == 0
    run(page, '"<b>Hello</b>" ui-label text!')
    expect(label).to_have_text("<b>Hello</b>")
    assert label.locator("b").count() == 0
    expect(button).to_be_hidden()
    page.evaluate("document.querySelector('#ui-button').remove()")
    run(page, '0 ui-label text! "lost" ui-button text!')
    expect(page.locator("#log .error").last).to_contain_text("unavailable")
    expect(label).to_have_text("<b>Hello</b>")
    page.close()
    print("PASS typed click, FIFO updates, reset, replacement, literal markup and unavailable controls")


def check_pending_click(browser):
    page = playground(browser)
    page.evaluate("""() => {
        const add = EventTarget.prototype.addEventListener;
        window.clicks = [];
        EventTarget.prototype.addEventListener = function(type, listener, options) {
            if (this.id === "ui-button" && type === "click") clicks.push(listener);
            return add.call(this, type, listener, options);
        };
        const Real = Worker;
        window.held = [];
        window.Worker = class {
            constructor(url) {
                this.worker = new Real(url);
                this.worker.onmessage = e => held.push(() => this.onmessage(e));
            }
            postMessage(message) {
                window.job = message.job;
                this.worker.postMessage(message);
            }
            terminate() { this.worker.terminate(); }
        };
    }""")
    example(page, "Click counter")
    page.locator("#ui-button").click()
    page.wait_for_function("held.length === 1")
    assert page.evaluate("job[1][1]") == 1
    expect(page.locator("#ui-label")).to_have_text("0")
    page.evaluate("""() => {
      const button = document.querySelector('#ui-button');
      for (let i=0; i<33; i++) button.click();
    }""")
    expect(page.locator("#log .error").last).to_have_text("Control event queue full")
    page.locator("#reset").click()
    page.locator("#run").click()
    page.evaluate("held.pop()(); clicks[0](new Event('click'))")
    expect(page.locator("#ui-label")).to_have_text("0")
    assert page.locator("#run").is_enabled()
    page.locator("#ui-button").click()
    page.wait_for_function("held.length === 1")
    page.evaluate("held.pop()()")
    expect(page.locator("#ui-label")).to_have_text("1")
    assert page.locator("#storage strong").inner_text() == "1"
    page.close()
    print("PASS reset during worker click, discarded queue and stale listener")


def check_graphics(browser):
    for touch in (False, True):
        page = playground(browser, touch)
        example(page, "Moving marker")
        canvas = page.locator("#ui-canvas")
        label = page.locator("#ui-label")

        def frame(index):
            expect(label).to_have_text(str(index))
            expect(page.locator("#storage strong")).to_have_text(str(index))
            # Read the actual backing store, independently of CSS and the view JSON.
            lit = canvas.evaluate("""c => {
                const rgba = c.getContext("2d").getImageData(0, 0, 24, 12).data;
                return Array.from({length: 288}, (_, i) => i).filter(i => rgba[4*i+3]);
            }""")
            assert lit == [index], (touch, lit, index)

        def point(x, y):
            canvas.scroll_into_view_if_needed()
            box = canvas.bounding_box()
            activate = page.touchscreen.tap if touch else page.mouse.click
            activate(box["x"] + (x + .5) * box["width"] / 24,
                     box["y"] + (y + .5) * box["height"] / 12)

        frame(0)
        point(3, 7)
        frame(171)
        page.locator("#ui-button").click()
        frame(172)
        canvas.press("ArrowUp")
        frame(148)
        canvas.press("ArrowDown")
        frame(172)
        point(7, 3)
        frame(79)
        point(23, 11)
        frame(287)
        page.locator("#ui-button").click()
        frame(0)
        assert page.evaluate("document.body.scrollWidth <= innerWidth")
        assert page.locator("#source").evaluate("e => e.scrollWidth === e.clientWidth")
        expect(page.locator("#ui-hint")).to_be_in_viewport()
        run(page, """3 variable n
            : bad ( i32 i32 -- )
                2drop 99 n ! 99 ui-label text!
                8 8 ui-canvas marker! 24 7 ui-canvas marker! ;
            3 ui-label text! 3 0 ui-canvas marker!
            ui-canvas ' bad on-point""")
        frame(3)
        point(3, 7)
        expect(page.locator("#log .error").last).to_contain_text("outside")
        frame(3)
        page.locator("#reset").click()
        expect(canvas).to_be_hidden()
        assert canvas.evaluate('c => !c.getContext("2d").getImageData(0,0,24,12).data.some(Boolean)')
        page.close()
    print("PASS desktop and touch marker pixels, wrap, error rollback and reset")


if __name__ == "__main__":
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
        check_controls(browser)
        check_pending_click(browser)
        check_graphics(browser)
        browser.close()
