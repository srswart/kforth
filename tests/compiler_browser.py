"""Exercise the compile API shipped inside the offline playground."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from playwright.sync_api import sync_playwright

from hosts import ROOT, build_compiler, library_args, library_files, portable_cases, run


def check_compiler(browser):
    html = (ROOT / "target/kforth.html").read_text(encoding="utf-8")
    # Import the exact embedded engine, including its data URL for kforth.wasm.
    url = re.search(r'import \{connect\} from "([^"]+)"', html)[1]
    page = browser.new_page(offline=True)
    requests = []
    workers = set()
    page.on("request", lambda req: requests.append(req.url))
    page.on("worker", lambda worker: workers.add(worker.url))
    cli = build_compiler()
    cases = {}
    with tempfile.TemporaryDirectory() as work:
        for name, _, _ in portable_cases():
            path = ROOT / name
            artifact = run([cli, "build", path, "--target", "wasm-direct", *library_args(name)],
                           work, "direct CLI").decode().strip()
            cases[name] = [path.read_text(encoding="utf-8"),
                           [p.read_text(encoding="utf-8") for p in library_files(name)],
                           list(Path(artifact).read_bytes())]
    fixtures = [(ROOT / f"tests/fixtures/{name}.kf").read_text(encoding="utf-8")
                for name in ("loan-error", "bad-stage")]
    page.evaluate("""async ([url, cases, [loan, stage]]) => {
        const {connect} = await import(url);
        const a = await connect(), b = await connect();
        function expect(ok, reason) {
            if (!ok) throw Error(reason);
        }
        function instance(result) {
            expect(!result.error && result.bytes instanceof Uint8Array, JSON.stringify(result.diagnostic));
            const m = new WebAssembly.Module(result.bytes);
            expect(!WebAssembly.Module.imports(m).length, "unexpected import");
            return new WebAssembly.Instance(m).exports;
        }
        function rejected(result, phase, fragment) {
            expect(result.error && !("bytes" in result) && !("exports" in result), "published stale artifact");
            const d = result.diagnostic;
            expect(d.stage === phase && d.message.includes(fragment), JSON.stringify(d));
            return d;
        }
        a.submit(": session-only ( -- i32 ) 7 ; 9");
        a.submit(": pending ( -- i32 )");
        const before = a.inspect();
        expect(before.continuing && before.stack[0].value === "9", "missing console setup");
        const results = {};
        for (const [name, [root, libs, expected]] of Object.entries(cases)) {
            const result = a.compile(root, libs);
            for (const artifact of [result, await a.isolated.compile(root, libs)]) {
                instance(artifact);
                expect(artifact.bytes.length === expected.length &&
                       artifact.bytes.every((x,i) => x === expected[i]), "different bytes from CLI: " + name);
            }
            results[name] = result;
        }
        const math = results["examples/math.kf"], combined = results["examples/library/combined.kf"];
        const depth = results["tests/fixtures/direct-depth.kf"], output = results["tests/fixtures/output.kf"];
        const [root, libs] = cases["examples/library/combined.kf"];
        expect(combined.sources.join() === "editor,Triple,Double,Base", "attachment identities");
        expect(instance(combined).combined(4) === 20, "shared dependency");
        expect(instance(b.compile(root, [...libs].reverse())).combined(-3) === -15, "order");
        expect(instance(b.compile(root, libs.map(s => s.replace("2 Base::Factor", "4 Base::Factor"))))
               .combined(4) === 28, "library edit");
        expect(instance(a.compile(root, libs)).combined(4) === 20, "cross-client leak");
        expect(depth.exports.find(w => w.name === "forward").output === null, "void result");
        expect(depth.exports.find(w => w.name === "measure-depth").inputs.join() === "i32", "hidden depth");
        expect(!output.exports.some(w => w.name.startsWith("__kf_")), "leaked helper");
        expect(math.exports.map(w => w.name).join() === "square,calculate" &&
               math.exports[1].inputs.join() === "i32,i32" && math.exports[1].output === "i32", "bad ABI");

        const plain = "export : answer ( -- i32 ) 42 ;";
        expect(instance(a.compile(plain)).answer() === 42, "export without main");
        expect(instance(a.compile(plain + " : main ( -- i32 ) 1 0 / ;")).answer() === 42, "executed main");
        rejected(a.compile(": main ( -- i32 ) 7 ;"), "emit", "exported word");
        rejected(a.compile("export : hidden ( -- i32 ) session-only ;"), "check", "unknown");
        const missing = rejected(a.compile(root), "check", "missing module");
        expect(missing.location.source === 0 && missing.location.column === 6, "root location");
        const edge = rejected(a.compile(root, libs.slice(0,2)), "link", "Base");
        expect(edge.location.source === 2 && edge.location.line === 2, "dependency location");
        const bad = rejected(a.compile(root, [libs[0], libs[1], libs[2].replace("module: Base\\n", "module: Base\\n" + loan)]),
                             "check", "borrowed");
        expect(bad.location.source === 3 && bad.location.line === 5 && bad.location.column === 5 &&
               bad.borrow.source === 3 && bad.borrow.line === 3 && bad.borrow.column === 16,
               JSON.stringify(bad));
        expect(rejected(a.compile(stage), "check", "division by zero").expansion.column === 61, "generation");
        const edited = "export : f ( -- ) \\"🙂\\" drop missing ;";
        const loc = rejected(a.compile(edited), "check", "unknown").location;
        expect(loc.column === [...edited.split("missing")[0]].length + 1 &&
               new TextDecoder().decode(new TextEncoder().encode(edited).slice(loc.start, loc.end)) === "missing",
               "Unicode offsets");
        const exact = plain.padEnd(65536);
        expect(instance(a.compile(exact)).answer() === 42, "input boundary");
        rejected(a.compile(exact + " "), "input", "64 KiB");
        rejected(a.compile(exact, libs), "input", "64 KiB");
        rejected(a.compile(plain, [null]), "input", "source");
        rejected(a.compile(" ".repeat(400000)), "input", "64 KiB");
        const chain = Array.from({length: 600}, (_, i) => "module: L" + i + " use: L" + (i+1) + " ;module");
        const long = rejected(a.compile(plain, chain), "link", "missing module");
        expect(long.truncated && long.location.source === 600 &&
               new TextEncoder().encode(long.message).length === 4096, "diagnostic limit");
        // Each execute must dispatch over every quoted target of the same effect.
        const names = Array.from({length: 280}, (_, i) => "h" + i);
        const wide = names.map(n => ": " + n + " ( i32 -- i32 ) 1+ ;").join(" ") +
            " export : call ( i32 -- i32 ) " + names.map(n => "' " + n + " execute ").join("") + ";";
        rejected(a.compile(wide), "limit", "1 MiB");
        expect(instance(a.compile(plain.replace("42", "43"))).answer() === 43, "edit recovery");
        expect(JSON.stringify(a.inspect()) === JSON.stringify(before), "REPL mutated");
        expect(!a.submit("1 ;").error && a.submit("session-only pending").text === "[ 9, 7, 1 ]", "lost session");
        expect(instance(math).calculate(3,4) === 49, "old copy expired");
        math.bytes.fill(0);
        expect(instance(a.compile(cases["examples/math.kf"][0])).calculate(3,4) === 49, "host mutation leaked");
    }""", [url, cases, fixtures])
    page.close()
    # Chromium reports loading an in-memory worker script as a request.
    assert len(workers) == len(cases) and all(url.startswith("blob:") for url in workers)
    assert set(requests) <= workers, [url[:80] for url in requests if url not in workers]
    print(f"PASS offline compiler, {len(cases)} CLI byte matches on both worker and synchronous paths, signatures, diagnostics and REPL isolation")


if __name__ == "__main__":
    subprocess.run([sys.executable, "web/build.py"], cwd=ROOT, check=True)
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
        check_compiler(browser)
        browser.close()
