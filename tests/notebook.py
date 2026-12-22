"""Replay the six-cell notebook from a single HTML file with networking disabled."""
import os
from pathlib import Path
import subprocess
import tempfile

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]


def exercise(page, work):
    page.goto((ROOT / "target/kforth-notebook.html").as_uri())
    expect(page.locator("#engine")).to_have_text("Wasm ready")
    page.locator("#run-all").click()
    expect(page.locator("#progress")).to_have_text("6 of 6 cells run")
    for cell, text in [
        ("order", "After −    [ -3 ]"), ("word", "Stack        [ 3 ]"),
        ("tests", "2 passed, 0 failed"), ("review", "2 passed, 0 failed"),
        ("loans", "cannot drop a borrowed Buffer"), ("wasm", "remaining(7) → 3"),
    ]:
        expect(page.locator(f"#{cell} output")).to_contain_text(text)

    expect(page.locator("#loans output")).not_to_contain_text("Stack   [ 3 ]")
    page.locator("#expr").fill("10 7 -")
    for _ in range(2):
        page.locator("#order .run").click()
        expect(page.locator("#order output")).to_contain_text("After −    [ 3 ]")
    page.locator("#observe").check()
    page.locator("#review .run").click()
    expect(page.locator("#review output")).to_contain_text("actual [-2, 11]")
    body = page.locator("#candidate").input_value()
    page.locator("#candidate").fill(body.replace("down @ + down ! -2", "drop -2"))
    page.locator("#review .run").click()
    expect(page.locator("#review output")).to_contain_text("2 passed, 0 failed")
    page.locator("#loan").fill("4 buffer & >R R> len nip")
    page.locator("#loans .run").click()
    expect(page.locator("#loans output")).to_contain_text("[ 4 ]")

    definition = page.locator("#definition").input_value()
    page.locator("#definition").fill(definition.replace("10 swap -", "drop 42"))
    expect(page.locator("#download")).to_be_hidden()
    for cell in ("word", "tests", "review", "wasm"):
        expect(page.locator(f"#{cell} output")).to_have_attribute("data-state", "stale")
    page.locator("#tests .run").click()
    expect(page.locator("#tests output")).to_contain_text("2 failed")
    page.locator("#wasm .run").click()
    expect(page.locator("#wasm output")).to_contain_text("remaining(7) → 42")

    # Make an edit in the same browser turn that starts a real compiler worker.
    page.evaluate("""() => {
        document.querySelector('#wasm .run').click();
        const field = document.querySelector('#definition');
        field.value += ' ';
        field.dispatchEvent(new Event('input', {bubbles:true}));
    }""")
    expect(page.locator("#wasm .run")).to_be_enabled()
    expect(page.locator("#wasm output")).to_have_attribute("data-state", "stale")
    expect(page.locator("#download")).to_be_hidden()
    page.locator("#definition").fill(definition)
    page.locator("#arg").fill("10")
    page.locator("#run-all").click()
    expect(page.locator("#wasm output")).to_contain_text("remaining(10) → 0")
    with page.expect_download() as saved:
        page.locator("#download").click()
    module = work / "bowling.wasm"
    saved.value.save_as(module)
    subprocess.run(["node", "-e", """
        const fs = require('fs');
        WebAssembly.instantiate(fs.readFileSync(process.argv[1])).then(({instance}) => {
          if (instance.exports.remaining(8) !== 2) process.exit(1);
        });
    """, module], check=True)
    page.get_by_text("Continue in the terminal cockpit", exact=True).click()
    with page.expect_download() as saved:
        page.locator("#source").click()
    cli = os.environ.get("KFORTH_BIN", str(ROOT / "target/debug/kforth"))
    subprocess.run([cli, "init", "bowling"], cwd=work, check=True, capture_output=True)
    saved.value.save_as(work / "bowling/main.kf")
    result = subprocess.check_output([cli, "test", "--project", "."], cwd=work / "bowling", text=True)
    assert "4 passed, 0 failed" in result, result


if __name__ == "__main__":
    with sync_playwright() as pw, tempfile.TemporaryDirectory() as tmp:
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
        page = browser.new_page(offline=True, reduced_motion="reduce")
        failures = []
        page.on("pageerror", lambda error: failures.append(str(error)))
        exercise(page, Path(tmp))
        page.set_viewport_size({"width": 375, "height": 812})
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        assert not failures, failures
        browser.close()
        print("PASS offline notebook, counterexamples, edit invalidation and both downloads")
