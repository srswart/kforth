"""Compile unsaved projects from the playground without running the REPL."""
import os
from pathlib import Path
import subprocess
import sys

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def check_compile_editor(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    def select(name):
        press("#examples")
        press(f'#choices button:text-is("{name}")')

    def state(expected):
        page.wait_for_selector(f'#build[data-state="{expected}"]')
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        return page.locator("#build").inner_text()

    def compile_sample(title, filename, results):
        select(title)
        assert editor.input_value() == (ROOT / "examples" / filename).read_text()
        press("#compile")
        state("ready")
        for name, n in results:
            if len(results) > 3:
                page.select_option("#export-name", name)
                press("#call-export")
            else:
                press(f"#build [data-export={name}]")
            assert f"{name} returned {n}" in state("called")
        press("#reset")
        select("Getting started")

    def selected():
        return editor.evaluate("e => document.activeElement === e && e.value.slice(e.selectionStart, e.selectionEnd)")

    page.wait_for_selector('#status[data-state="ready"]')
    assert page.locator("#compile").count() == 1, "missing Compile action"
    editor = page.locator("#source")
    press("#reset")
    page.locator("#command").fill("9")
    press("#prompt button")
    select("Modules and libraries")
    root = editor.input_value().replace("4 combined", "5 combined")
    editor.fill(root)
    press("#compile")
    ready = state("ready")
    assert "combined" in ready and "bytes" in ready and "Revision" in ready
    press("#libraries")
    page.locator("#library-list summary").first.click()
    press("#library-list .edit-library >> nth=0")
    assert "module: Base" in editor.input_value() and state("ready") == ready
    base = editor.input_value()
    loan = (ROOT / "tests/fixtures/loan-error.kf").read_text()
    editor.fill(base.replace("module: Base\n", "module: Base\n" + loan))
    assert "bytes" not in state("changed")
    editor.press("Control+Shift+Enter")
    message = state("error")
    assert "borrowed" in message and "base.kf:5:5" in message and "base.kf:3:16" in message
    press("#back-root")
    assert editor.input_value() == root
    press("#build [data-site=location]")
    assert selected() == "drop"
    page.locator("#build [data-site=borrow]").press("Enter")
    assert selected() == "&"
    editor.fill(base)
    press("#compile")
    assert "combined" in state("ready") and state("ready") != ready
    assert page.locator("#stack .value").all_inner_texts() == ["9"]
    press("#run")
    assert page.locator("#stack .value").all_inner_texts() == ["25"]
    press("#libraries")
    press("#clear-libs")
    press("#close-libs")
    assert editor.input_value() == root and "bytes" not in state("changed")
    press("#compile")
    assert "combined.kf:1:6" in state("error")
    press("#build [data-site=location]")
    assert selected() == "Double"
    select("Arithmetic")
    editor.fill('\n' * 35 + 'export : f ( -- ) "🙂" drop ' + ' ' * 100 + 'missing ;')
    press("#compile")
    assert "main.kf:36:128" in state("error")
    press("#build [data-site=location]")
    assert selected() == "missing" and editor.evaluate("e => e.scrollTop > 0 && e.scrollLeft > 0")
    editor.fill((ROOT / "tests/fixtures/bad-stage.kf").read_text())
    press("#compile")
    assert "division by zero" in state("error")
    press("#build [data-site=expansion]")
    assert selected() == "broken"
    editor.fill(": main ( -- i32 ) 42 ;")
    press("#compile")
    assert "exported word" in state("error") and not page.locator("#build button").count()
    # Two different files may share a basename. Open the exact attachment
    # even if the error follows CRLF line endings and non-BMP text.
    press("#libraries")
    bad = 'module: Bad\r\n: badword ( -- ) "🙂" drop missing ;\r\n;module'
    page.locator("#library-input").set_input_files([
        {"name": "copy.kf", "mimeType": "text/plain", "buffer": body.encode()}
        for body in ["module: Good ;module", bad]
    ])
    page.wait_for_function("document.querySelectorAll('#library-list summary').length === 2")
    press("#close-libs")
    editor.fill("export : answer ( -- i32 ) 42 ;")
    press("#compile")
    assert "Library 2 · copy.kf:2:27" in state("error")
    press("#build [data-site=location]")
    assert selected() == "missing" and editor.input_value().startswith("module: Bad")
    fixed = editor.input_value().replace("missing", "")
    editor.fill(fixed)
    press("#compile")
    assert "answer" in state("ready")
    with page.expect_download() as download:
        press("#save")
    assert download.value.suggested_filename == "copy.kf"
    assert download.value.path().read_text() == fixed
    press("#reset")
    assert page.locator("#build").is_hidden() and editor.input_value() == fixed
    select("Getting started")
    print("PASS unsaved project, navigable root, loan and expansion, recovery", "touch" if touch else "desktop")

    # Attach the bundled source to an existing project without replacing its root.
    editor.fill("use: Numeric export : limit ( -- i32 ) 11 0 10 clamp ; : main ( -- i32 ) limit ;")
    press("#compile")
    assert "missing module" in state("error")
    press("#libraries")
    assert page.locator("#add-numeric").count(), "missing Numeric attachment"
    press("#add-numeric")
    assert page.is_disabled("#add-numeric")
    assert page.locator("#library-list pre").text_content() == (ROOT / "stdlib/numeric.kf").read_text()
    press("#close-libs")
    press("#run")
    assert page.locator("#stack .value").all_text_contents() == ["10"]
    press("#compile")
    state("ready")
    press("#build [data-export=limit]")
    assert "limit returned 10" in state("called")
    press("#libraries")
    press("#clear-libs")
    press("#close-libs")
    state("changed")
    assert not page.locator("#download-wasm").count()
    select("Numeric helpers")
    assert editor.input_value() == (ROOT / "examples/clamp.kf").read_text()
    press("#compile")
    state("ready")
    page.select_option("#export-name", "clamp")
    for field, n in zip(page.locator("#arguments input").all(), ["5", "10", "0"], strict=True):
        field.fill(n)
    press("#call-export")
    assert "clamp returned 5" in state("called")
    press("#reset")
    select("Getting started")
    print("PASS Numeric attachment, interpreter, removal and compiled example", "touch" if touch else "desktop")

    root = (ROOT / "examples/ranges.kf").read_text()
    editor.fill(root)
    press("#libraries")
    for name in ("bytes", "text"):
        button = "#add-" + name
        assert page.locator(button).count(), f"missing {name} attachment"
        press(button)
        assert page.is_disabled(button)
    assert page.locator("#library-list pre").all_text_contents() == [
        (ROOT / f"stdlib/{name}.kf").read_text() for name in ("bytes", "text")
    ]
    press("#close-libs")
    press("#run")
    assert page.locator("#stack .value").all_text_contents() == ["2"]
    select("Text and bytes")
    assert editor.input_value() == root
    press("#compile")
    state("ready")
    for name, count, expected in [("prefix-size", 1, None), ("prefix-size", 2, 2), ("octet", 1, 169)]:
        page.select_option("#export-name", name)
        page.locator("#arguments input").fill(str(count))
        press("#call-export")
        if expected is None:
            assert "Call failed" in state("error")
        else:
            assert f"{name} returned {expected}" in state("called")
    press("#reset")
    select("Getting started")
    print("PASS UTF-8 cut, recovery and raw byte copy", "touch" if touch else "desktop")

    press("#libraries")
    assert page.locator("#add-sequences").count(), "missing Sequences module"
    press("#add-sequences")
    assert page.is_disabled("#add-sequences")
    assert page.locator("#library-list pre").text_content() == (ROOT / "stdlib/sequences.kf").read_text()
    press("#close-libs")
    editor.fill("use: Sequences 3 7 int-pair &mut Ints.pop swap & len nip")
    press("#run")
    assert page.locator("#stack .value").all_text_contents() == ["1", "7"]  # The browser displays the top first.
    compile_sample("Typed sequences", "sequence-demo.kf",
                   [("last", 7), ("remaining", 1), ("label-size", 6)])
    print("PASS sequence attachment, pop, length and nested string", "touch" if touch else "desktop")

    press("#libraries")
    assert page.locator("#add-maps").count(), "missing Maps module"
    press("#add-maps")
    assert page.is_disabled("#add-maps")
    assert page.locator("#library-list pre").text_content() == (ROOT / "stdlib/maps.kf").read_text()
    press("#close-libs")
    editor.fill('use: Maps "A" string 0 one-entry & "A" string IntMap.has? nip')
    press("#run")
    assert page.locator("#stack .value").all_text_contents() == ["-1"]
    compile_sample("Ordered maps", "map-demo.kf",
                   [("score", 7), ("count", 2), ("first-score", 7), ("has-zero", -1), ("missing", 0)])
    print("PASS Maps attachment, replacement order and stored zero", "touch" if touch else "desktop")

    compile_sample("Sequence sum", "sequence-sum.kf",
                   [("total", 8), ("empty", 0), ("order", 368)])
    compile_sample("Word frequency", "word-frequency.kf",
                   [("coffee", 2), ("tea", 1), ("first-count", 2)])
    print("PASS fold and word frequency examples", "touch" if touch else "desktop")


def check_compile_order(browser):
    page = browser.new_page(offline=True)
    page.set_default_timeout(5000)
    # Delay delivery only. Both requests still compile real Wasm in the shipped engine.
    html = (ROOT / "target/kforth.html").read_text()
    start = "engine = await connect(controls.available);"
    page.set_content(html.replace(start, start + """
        const direct = engine.isolated.compile;
        window.held = [];
        window.current = () => compiler.current?.exports[0].name ?? null;
        engine.isolated.compile = async (...args) => {
          const result = await direct(...args);
          return new Promise((resolve, reject) => held.push({finish: () => resolve(result), reject}));
        };
    """))
    page.wait_for_selector('#status[data-state="ready"]')

    def build(source, count=1):
        if source is not None:
            page.locator("#source").fill(source)
        page.locator("#compile").click()
        page.wait_for_function("n => held.length === n", arg=count)
        assert page.locator("#build").get_attribute("data-state") == "pending"
        assert page.evaluate("current()") is None

    good = "export : first ( -- i32 ) 1 ;"
    build(good)
    build(good.replace("first", "second"), 2)
    page.evaluate("held.pop().finish()")
    assert page.evaluate("current()") == "second"
    page.evaluate("held.pop().finish()")
    assert page.evaluate("current()") == "second"
    build(None)
    build(None, 2)
    page.evaluate("held.pop().reject(Error('interrupted'))")
    page.evaluate("held.pop().finish()")
    assert "interrupted" in page.locator("#build").inner_text() and page.evaluate("current()") is None
    for selector in ("#reset", "#choices button:text-is('Arithmetic')", "#source"):
        build(good)
        if selector == "#source":
            page.locator(selector).fill("changed")
        else:
            if selector.startswith("#choices"):
                page.locator("#examples").click()
            page.locator(selector).click()
        page.evaluate("held.pop().finish()")
        assert page.evaluate("current()") is None
        assert page.locator("#build").get_attribute("data-state") not in ("pending", "ready")
    build(good)
    page.locator("#libraries").click()
    page.locator("#library-input").set_input_files(ROOT / "examples/library/base.kf")
    page.wait_for_function("document.querySelector('#library-list').children.length === 1")
    page.locator("#close-libs").click()
    page.evaluate("held.pop().finish()")
    assert page.evaluate("current()") is None
    build(None)
    page.locator("#upload").set_input_files(ROOT / "examples/math.kf")
    page.get_by_text("math.kf", exact=True).wait_for()
    page.evaluate("held.pop().finish()")
    assert page.evaluate("current()") is None
    page.close()
    print("PASS reverse delivery, repeated builds, late success after reset, replacement and edit")


if __name__ == "__main__":
    subprocess.run([sys.executable, "web/build.py"], cwd=ROOT, check=True)
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
        for width in (1280, 360):
            page = browser.new_page(offline=True, has_touch=width == 360, viewport={"width": width, "height": 800})
            page.set_default_timeout(5000)
            page.set_content((ROOT / "target/kforth.html").read_text())
            check_compile_editor(page, width == 360)
            page.close()
        check_compile_order(browser)
        browser.close()
