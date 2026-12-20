"""Run the edit-to-download workflow in fresh browser profiles without a network."""
from hashlib import sha256
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from compiler_exports import check_saved_call
from hosts import ROOT, build_compiler, run

TARGET = ROOT / "target"
SOURCE = """use: Calc
export : diff ( i32 i32 -- i32 ) Calc::delta ;
export : spin ( -- ) BEGIN 0 UNTIL ;
""" + (ROOT / "examples/format.kf").read_text()
LIBRARY = """module: Calc
  pub : delta ( i32 i32 -- i32 ) - dup . cr ;
;module
"""
REPORT = "A   B\nAB\n7 \n"


def reference_module():
    # Build from the intended final files, independently of the editor contents.
    cli = build_compiler()
    with TemporaryDirectory() as work:
        root, lib = Path(work) / "main.kf", Path(work) / "calc.kf"
        root.write_text(SOURCE, encoding="utf-8")
        lib.write_text(LIBRARY, encoding="utf-8")
        path = run([cli, "build", root, "--lib", lib, "--target", "wasm-direct"], work, "offline reference")
        return Path(path.decode().strip()).read_bytes()


class Workflow:
    def __init__(self, page, touch, record):
        self.page = page
        self.touch = touch
        self.record = record
        self.editor = page.locator("#source")
        self.panel = page.locator("#build")

    def target(self, selector):
        self.record["step"] = selector
        node = self.page.locator(selector)
        assert node.is_visible() and node.is_enabled(), f"unavailable {selector}"
        if self.touch:
            node.scroll_into_view_if_needed()
            assert node.evaluate("""e => {
                const r = e.getBoundingClientRect();
                const size = e.closest("#build, #compile") ? 32 : 24;
                return r.width >= size && r.height >= size && r.left >= 0 && r.right <= innerWidth &&
                    e.contains(document.elementFromPoint(r.x + r.width/2, r.y + r.height/2));
            }"""), f"touch target {selector}"
        else:
            # Do not use locator.press() here. It would focus even a skipped control.
            for _ in range(16):
                key = node.evaluate("""e => {
                    if (document.activeElement === e) return null;
                    const pos = e.compareDocumentPosition(document.activeElement);
                    return pos & Node.DOCUMENT_POSITION_FOLLOWING ? "Shift+Tab" : "Tab";
                }""")
                if not key:
                    break
                self.page.keyboard.press(key)
            else:
                raise AssertionError(f"unreachable by Tab: {selector}")
        return node

    def press(self, selector):
        node = self.target(selector)
        if self.touch:
            node.tap()
        else:
            self.page.keyboard.press("Enter")

    def state(self, expected):
        self.record["step"] = "wait for " + expected
        self.page.wait_for_selector(f'#build[data-state="{expected}"]')
        assert self.panel.evaluate("""e => document.documentElement.scrollWidth <= innerWidth &&
            e.scrollWidth <= e.clientWidth"""), f"horizontal overflow in {expected}"

    def console(self, line, value):
        self.page.fill("#command", line)
        self.press("#prompt button")
        self.record["step"] = "console " + line
        self.page.wait_for_function("""v => document.querySelector('#stack .value')?.textContent === v""",
                                    arg=value)
        assert self.page.locator("#stack .value").all_text_contents() == [value]

    def repair(self):
        self.editor.fill(SOURCE)
        self.press("#libraries")
        # The linker quotes a broken header in full, even if it has no word breaks.
        bad = "x" * 1000
        before = LIBRARY.replace("- dup", "+ dup")
        with self.page.expect_file_chooser() as picker:
            self.press("#choose-libs")
        picker.value.set_files({"name": "calc.kf", "mimeType": "text/plain",
                                "buffer": before.replace("module:", bad).encode()})
        self.page.wait_for_selector("#library-list summary")
        self.press("#close-libs")
        self.press("#compile")
        self.state("error")
        assert bad in self.panel.inner_text() and "calc.kf:1:1" in self.panel.inner_text()
        assert self.panel.evaluate("e => e.scrollHeight > e.clientHeight")
        self.press("#build [data-site=location]")
        assert self.page.inner_text("#filename") == "calc.kf"
        assert self.editor.evaluate("""e => document.activeElement === e &&
            e.value.slice(e.selectionStart, e.selectionEnd)""") == bad
        self.page.keyboard.insert_text("module:")
        assert self.editor.input_value() == before
        self.state("changed")

    def rebuild(self):
        self.press("#compile")
        self.state("ready")
        assert self.page.is_visible("#download-wasm")
        self.editor.fill(LIBRARY)
        self.state("changed")
        assert not self.page.locator("#download-wasm, #export-form").count()
        if self.touch:
            self.press("#compile")
        else:
            self.page.keyboard.press("Control+Shift+Enter")
        self.state("ready")

    def call(self, name, *args):
        select = self.target("#export-name")
        if self.touch:
            select.select_option(name)
        else:
            self.page.keyboard.press("Home")
            for _ in range(select.locator("option").count()):
                if select.input_value() == name:
                    break
                self.page.keyboard.press("ArrowDown")
        assert select.input_value() == name
        assert self.page.locator("#arguments input").count() == len(args)
        for i, arg in enumerate(args, 1):
            field = self.target(f"#arguments input:nth-child({i})")
            if self.touch:
                field.tap()
            self.page.keyboard.insert_text(str(arg))
        self.press("#call-export")

    def exercise(self):
        self.call("diff", -17, 5)
        self.state("called")
        assert self.page.text_content("#call-value") == "-22"
        assert self.page.text_content("#call-output") == "-22 \n"
        with self.page.expect_worker() as started:
            self.call("spin")
        self.state("calling")
        with started.value.expect_event("close"):
            self.console("1 +", "10")
            self.press("#stop-build")
        self.state("stopped")
        assert not self.page.locator("#call-value, #call-output").count()
        self.call("report")
        self.state("called")
        assert self.page.text_content("#call-value") == "7"
        assert self.page.text_content("#call-output") == REPORT
        assert not self.page.locator("#log .output").count()

    def download(self):
        with self.page.expect_download() as saved:
            self.press("#download-wasm")
        file = saved.value
        try:
            data = file.path().read_bytes()
            self.record["artifact"] = dict(filename=file.suggested_filename, size=len(data),
                                           sha256=sha256(data).hexdigest())
            assert file.suggested_filename == "main.wasm"
            return data
        finally:
            file.delete()


def check_network(record):
    workers = set(record["workers"])
    assert all(url.startswith("blob:") for url in workers)
    unexpected = [url for url in record["offline"] if url not in workers]
    assert not unexpected, f"offline request {unexpected[0]}"


def check_bytes(data, expected):
    assert data == expected, "obsolete module"


def detects(reason, check, *args):
    try:
        check(*args)
    except AssertionError as error:
        if str(error) == reason:
            return
        raise
    raise AssertionError(f"missed control: {reason}")


def inject_old_reply(page):
    # Preserve real compilation. Simulate publishing the first library build
    # under the second request's ID, as if a revision check had been lost.
    page.evaluate("""() => {
        let previous;
        window.Worker = class extends Worker {
            constructor(url) {
                super(url);
                this.addEventListener("message", event => {
                    if (!event.data.result?.bytes) return;
                    if (previous) event.data.result = previous;
                    else previous = event.data.result;
                });
            }
        };
    }""")


def run_case(browser, base, standalone, touch, expected, control):
    width, height = (320, 640) if touch else (1280, 820)
    kind = "standalone" if standalone else "hosted"
    label = f"{kind}-{width}-{control or 'workflow'}"
    record = dict(browser=browser.version, viewport=[width, height], case=label, step="load",
                  startup=[], offline=[], workers=[], errors=[])
    folder = TARGET / "compiler-offline"
    folder.mkdir(exist_ok=True)
    with browser.new_context(offline=standalone, service_workers="block", has_touch=touch,
                             is_mobile=touch, viewport=dict(width=width, height=height)) as context:
        context.set_default_timeout(6000)
        offline = standalone
        context.on("request", lambda req: record["offline" if offline else "startup"].append(req.url))
        context.route("**/*", lambda route: route.continue_() if not offline and
                      route.request.url.startswith(base) else route.abort())
        page = context.new_page()
        page.on("worker", lambda worker: record["workers"].append(worker.url))
        page.on("pageerror", lambda error: record["errors"].append(str(error)[:200]))
        ui = Workflow(page, touch, record)
        try:
            if standalone:
                page.set_content((TARGET / "kforth.html").read_text(encoding="utf-8"))
            else:
                page.goto(base)
            page.wait_for_selector('#status[data-state="ready"]')
            offline = True
            context.set_offline(True)
            assert not page.evaluate("navigator.onLine")
            assert all(url.startswith(base) for url in record["startup"])
            if control == "request":
                url = base + "unexpected.kf"
                assert page.evaluate("url => fetch(url).then(() => false, () => true)", url)
                detects(f"offline request {url}", check_network, record)
            elif control == "hidden":
                page.add_style_tag(content="#compile {display:none}")
                detects("unavailable #compile", ui.target, "#compile")
            else:
                ui.console(": triple ( i32 -- i32 ) 3 * ; 9", "9")
                ui.repair()
                if control == "stale":
                    inject_old_reply(page)
                ui.rebuild()
                if control == "stale":
                    stale = ui.download()
                    check_saved_call(browser, stale, "diff", [-17, 5], -12, "-12 \n")
                    detects("obsolete module", check_bytes, stale, expected)
                else:
                    ui.exercise()
                    data = ui.download()
                    check_bytes(data, expected)
                    check_saved_call(browser, data, "diff", [-17, 5], -22, "-22 \n")
                    check_saved_call(browser, data, "report", [], 7, REPORT)
                    ui.press("#reset-build")
                    assert ui.panel.is_hidden()
                    ui.console("triple", "30")
            if control != "request":
                check_network(record)
            assert not record["errors"], record["errors"]
        except Exception as error:
            record["failure"] = str(error)[:500]
            print(f"FAIL {label} in Chromium {browser.version} at {width}x{height}: {record['step']}")
            page.screenshot(path=folder / f"{label}.png", timeout=3000)
            raise
        finally:
            (folder / f"{label}.json").write_text(json.dumps(record, indent=2) + "\n")
    print("PASS", label, len(record["workers"]), "workers", record.get("artifact", {}).get("sha256", ""))


def check_compiler_offline(browser, base):
    expected = reference_module()
    for standalone in (False, True):
        for touch in (False, True):
            run_case(browser, base, standalone, touch, expected, None)
    for control in ("request", "hidden", "stale"):
        run_case(browser, base, False, True, expected, control)
