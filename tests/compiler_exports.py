"""Exercise the playground's typed calls and the actual saved Wasm file."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from playwright.sync_api import sync_playwright

from hosts import ROOT, build_compiler, run


def check_saved_call(browser, data, name, args, expected, text):
    with browser.new_page(offline=True) as host:
        # A separate browser context, no playground scripts, imports or shared memory.
        actual = host.evaluate("""([data, name, args]) => {
            const module = new WebAssembly.Module(new Uint8Array(data));
            const e = new WebAssembly.Instance(module).exports;
            const value = e[name](...args) ?? null;
            const length = e.__kf_output_len?.() ?? 0;
            const output = length ? new TextDecoder("utf-8", {fatal:true, ignoreBOM:true}).decode(
              new Uint8Array(e.memory.buffer, e.__kf_output_ptr(), length)) : "";
            return [WebAssembly.Module.imports(module), value, output];
        }""", [list(data), name, args])
    assert actual == [[], expected, text], actual


def check_compiler_exports(browser):
    page = browser.new_page(offline=True, has_touch=True, viewport={"width": 360, "height": 820})
    page.set_default_timeout(6000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)[:140]))
    page.evaluate("""() => {
      window.calls = 0;
      window.created = 0;
      window.downloads = new Set();
      const post = Worker.prototype.postMessage;
      Worker.prototype.postMessage = function(job, transfer) {
        if (job.kind === "invoke") calls++;
        return post.call(this, job, transfer);
      };
      const create = URL.createObjectURL, revoke = URL.revokeObjectURL;
      URL.createObjectURL = blob => {
        const url = create(blob);
        if (blob.type === "application/wasm") { created++; downloads.add(url); }
        return url;
      };
      URL.revokeObjectURL = url => { downloads.delete(url); revoke(url); };
    }""")
    page.set_content((ROOT / "target/kforth.html").read_text())
    page.wait_for_selector('#status[data-state="ready"]')
    editor = page.locator("#source")
    select = page.locator("#export-name")
    fields = page.locator("#export-form input")
    save = page.locator("#download-wasm")
    output = page.locator("#call-output")
    value = page.locator("#call-value")
    cli = build_compiler()

    def state(name):
        page.wait_for_selector(f'#build[data-state="{name}"]')
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")

    def example(name):
        page.click("#examples")
        page.get_by_role("button", name=name, exact=True).click()

    def compile_project():
        page.click("#compile")
        state("ready")
        assert select.count() and save.count(), "missing typed exports or Wasm download"

    def choose(name, *args):
        select.select_option(name)
        assert fields.count() == len(args)
        for index, arg in enumerate(args):
            fields.nth(index).fill(str(arg))

    def invoke(name, args, expected, text=""):
        choose(name, *args)
        page.tap("#call-export")
        state("called")
        assert value.text_content() == str(expected)
        assert output.all_text_contents() == ([text] if text else [])

    def download(filename, name, args, expected, text="", root=None, libraries=()):
        with page.expect_download() as saved:
            save.click()
        assert saved.value.suggested_filename == filename
        data = saved.value.path().read_bytes()
        with tempfile.TemporaryDirectory() as work:
            path = Path(work) / "edited.kf"
            path.write_text(root or editor.input_value(), encoding="utf-8")
            options = []
            for i, source in enumerate(libraries):
                lib = Path(work) / f"lib{i}.kf"
                lib.write_text(source, encoding="utf-8")
                options.extend(["--lib", lib])
            wasm = run([cli, "build", path, "--target", "wasm-direct", *options], work, "CLI build").decode().strip()
            assert data == Path(wasm).read_bytes()
        check_saved_call(browser, data, name, args, expected, text)
        return data

    page.fill("#command", "9")
    page.press("#command", "Enter")
    example("Arithmetic")
    compile_project()
    assert select.locator("option").all_text_contents() == [
        "square ( i32 -- i32 )", "calculate ( i32 i32 -- i32 )"]
    invoke("calculate", [3, 4], 49)
    for width in (320, 360):
        page.set_viewport_size({"width": width, "height": 820})
        invoke("calculate", [-2147483648, 2147483647], 1)
        assert fields.evaluate_all("inputs => inputs.every(i => i.scrollWidth <= i.clientWidth)")
    original = download("main.wasm", "calculate", [3, 4], 49)
    page.evaluate("window.oldSave = document.querySelector('#download-wasm')")
    editor.fill(editor.input_value().replace("+ square", "- square"))
    state("changed")
    assert not select.count() and not save.count() and not value.count()
    assert page.evaluate("downloads.size === 0")
    compile_project()
    assert page.evaluate("() => { const count = created; oldSave.click(); return created === count }")
    invoke("calculate", [3, 4], 1)
    assert download("main.wasm", "calculate", [3, 4], 1) != original
    page.set_viewport_size({"width": 1280, "height": 850})
    example("Console output")
    compile_project()
    report = "A   B\nAB\n7 \n"
    invoke("report", [], 7, report)
    download("main.wasm", "report", [], 7, report)
    invoke("gap", [0], "void", "AB\n")

    example("Modules and libraries")
    root = editor.input_value()
    compile_project()
    invoke("combined", [4], 20)
    page.click("#libraries")
    page.locator("#library-list summary").first.click()
    page.locator("#library-list .edit-library").first.click()
    editor.fill(editor.input_value().replace("Factor.n * ;", "Factor.n * 1+ ;"))
    state("changed")
    assert not save.count()
    compile_project()
    invoke("combined", [4], 22)
    libraries = [editor.input_value()]
    libraries.extend((ROOT / f"examples/library/{n}.kf").read_text() for n in ("double", "triple"))
    download("combined.wasm", "combined", [4], 22, root=root, libraries=libraries)
    print("PASS typed exports, CLI-identical downloads after root and library edits, external report")

    example("Arithmetic")
    editor.fill((ROOT / "examples/numbers.kf").read_text())
    compile_project()
    invoke("signed-pair", [-17, 5], 1)
    invoke("signed-pair", [5, -17], 5)
    before = page.evaluate("calls")
    fields.last.evaluate("e => e.remove()")
    page.click("#call-export")
    assert "signature" in page.inner_text("#argument-error") and page.evaluate("calls") == before
    select.select_option("timer")
    for bad in ("", " ", "1.5", "1e2", "12x", "0x20", "+", "-2147483649", "2147483648"):
        choose("signed-pair", 8, bad)
        fields.last.press("Enter")
        assert page.locator("#argument-error").inner_text(), bad
        assert page.evaluate("calls") == before and not value.count() and not output.count()
        assert fields.last.evaluate("e => e === document.activeElement")
    fields.last.fill("2")
    fields.last.press("Enter")
    state("called")
    assert value.text_content() == "-4"
    editor.fill("export : echo ( i32 -- i32 ) ;")
    compile_project()
    for n in ("-2147483648", "+2147483647", "0"):
        invoke("echo", [n], int(n))
    page.locator("#upload").set_input_files(ROOT / "tests/fixtures/output.kf")
    page.get_by_text("output.kf", exact=True).wait_for()
    compile_project()
    invoke("scalar", [128578], 128578, "🙂")
    choose("risky", 0)
    page.click("#call-export")
    state("error")
    assert "trap" in page.inner_text("#build").lower() and not value.count() and not output.count()
    invoke("quiet", [], 9)
    download("output.wasm", "quiet", [], 9)
    page.click("#reset-build")
    assert page.evaluate("!downloads.size") and not save.count() and not select.count()
    assert page.locator("#stack .value").all_text_contents() == ["9"]
    assert not errors, errors
    page.close()
    print("PASS strict i32 inputs, operand order, keyboard recovery, Unicode, void, zero and traps")


if __name__ == "__main__":
    subprocess.run([sys.executable, "web/build.py"], cwd=ROOT, check=True)
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
        check_compiler_exports(browser)
        browser.close()
