"""Walk the public learning path with a real browser and the offline engine."""
import os
import re
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "target"
LESSONS = [
    ("stack", "swap -", 3),
    ("words", ": ticket-price ( i32 -- i32 ) 4 * ;\n: checkout ( i32 -- i32 ) ticket-price 2 + ;", 3),
    ("decisions", ": charge ( i32 -- i32 ) dup 12 < IF 2 + THEN ;", 3),
    ("ownership", ': stamp ( String -- String ) &mut "!" push ;', 3),
    ("results", "use: Text\n: reply ( Buffer -- i32 ) parse-decimal-result MATCH WHEN DecimalResult.Ok drop 0 WHEN DecimalResult.Err MATCH WHEN DecimalError.InvalidSyntax 1 WHEN DecimalError.OutOfRange 2 ENDMATCH ENDMATCH ;", 3),
    ("options", "MATCH WHEN Some nip WHEN None ENDMATCH", 3),
]


EXAMPLES = {
    "stack": ("[ 12 ]", "[ 20  12 ]"),
    "words": ("[ 12 ]", "[ 99  14 ]"),
    "decisions": ("[ 8  -1 ]", "2 passed, 0 failed"),
    "results": ("Ticket.Count(0)", "Text::DecimalResult.Err(Text::DecimalError.OutOfRange)"),
    "options": ("?i32.Some(0)  ?i32.None", "[ 0  -1 ]"),
    "ownership": ("[ 7  7 ]", "cannot drop a borrowed String"),
}


def walk(page, url):
    page.goto(url)
    expect(page.locator("#path-index")).to_be_visible()
    page.get_by_role("link", name="Start the first lesson").click()
    for slug, solution, count in LESSONS:
        lesson = page.locator(f"#lesson-{slug}")
        expect(lesson).to_be_visible()
        for cell in lesson.locator(".cell").all():
            cell.get_by_role("button").click()
            expect(cell.locator("output")).to_have_attribute("data-state", re.compile("done|error"))
        for n, observation in enumerate(EXAMPLES[slug]):
            expect(lesson.locator("output").nth(n)).to_contain_text(observation)
        challenge = lesson.locator(".challenge")
        expect(challenge.locator("output")).to_have_attribute("data-state", "error")
        if slug == "options":
            expect(challenge.locator("output")).to_contain_text("1 passed, 2 failed")
            lookup = lesson.locator(".cell").first
            field = lookup.locator("textarea")
            field.fill(field.input_value().replace("one-entry ;", 'one-entry "red" string tally ;'))
            lookup.get_by_role("button").click()
            expect(lookup.locator("output")).to_contain_text("?i32.Some(1)  ?i32.None")
        challenge.locator("textarea").fill(solution)
        expect(challenge.locator("output")).to_have_attribute("data-state", "stale")
        challenge.get_by_role("button").click()
        expect(challenge.locator("output")).to_contain_text(f"{count} passed, 0 failed")
        lesson.get_by_role("link", name="Learning path", exact=True).click()
        expect(page.locator(f'#path-index a[href="#{slug}"] .pass')).to_have_text("Checked")
        page.go_back()
        expect(challenge.locator("textarea")).to_have_value(solution)
        lesson.get_by_role("link", name=re.compile("^Next")).click()
    expect(page.locator("#start")).to_be_visible()
    page.locator("#wasm .run").click()
    expect(page.locator("#wasm output")).to_contain_text("remaining(7) → 3")
    page.locator("header").get_by_role("link", name="Learning path").click()
    expect(page.locator("#path-index")).to_be_visible()
    page.get_by_role("link", name="Start the first lesson").click()
    challenge = page.locator("#lesson-stack .challenge")
    challenge.locator("textarea").fill("-")
    page.locator("#lesson-stack").get_by_role("link", name="Learning path", exact=True).click()
    expect(page.locator('#path-index a[href="#stack"] .pass')).to_be_empty()


def main():
    assert (OUT / "kforth-learn.html").is_file(), "Build the offline path with python3 web/build.py"
    with sync_playwright() as pw, ThreadingHTTPServer(("127.0.0.1", 0), partial(
        SimpleHTTPRequestHandler, directory=OUT / "playground"
    )) as server:
        Thread(target=server.serve_forever, daemon=True).start()
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
        for url, offline, width in [
            ((OUT / "kforth-learn.html").as_uri(), True, 375),
            (f"http://127.0.0.1:{server.server_port}/learn.html", False, 1280),
        ]:
            page = browser.new_page(offline=offline, viewport={"width": width, "height": 900}, reduced_motion="reduce")
            errors = []
            page.on("pageerror", lambda error: errors.append(str(error)))
            walk(page, url)
            page.goto(url + "#ownership")
            expect(page.locator("#lesson-ownership")).to_be_visible()
            expect(page.locator("header")).to_be_in_viewport()
            page.goto(url + "#wasm")
            expect(page.locator("#wasm")).to_be_in_viewport()
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
            assert not errors, errors
            page.close()
        server.shutdown()
        browser.close()
    print("PASS six notebooks, case repairs, navigation, capstone, HTTP and offline")


if __name__ == "__main__":
    main()
