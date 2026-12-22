"""Build and test the actual static site on a temporary loopback port."""
import argparse
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
from statistics import median
import subprocess
import sys
import tempfile
from threading import Thread

from playwright.sync_api import sync_playwright

from compiler_browser import check_compiler
from browser_bundles import check_bundles
from compiler_offline import check_compiler_offline
from compiler_workers import check_compiler_workers
from compiler_exports import check_compiler_exports
from compile_editor import check_compile_editor, check_compile_order
from controls import check_controls, check_graphics, check_pending_click
from task_browser import check_workers
from hosts import ASCII, CASES, INVENTORY, build_compiler, library_args, library_files, run

ROOT = Path(__file__).resolve().parents[1]


class Static(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def check_assertions(page):
    rows = page.evaluate("""async () => {
        const engine = await (await import("./engine.js")).connect();
        const inputs = ["7 variable n 42", "test: a T{ 9 n ! 65 emit ->",
            "}T T{ n @ -> 7 }T ;", "test: b T{ 9 n ! 1 -> 0 }T ;",
            "test: c T{ drop -> trap }T ;", "n @"];
        return inputs.map(x => engine.submit(x));
    }""")
    assert rows[1]["continuing"] and rows[2]["text"] == "2 passed, 0 failed", rows
    assert all(r["output"] == "" for r in rows), rows
    assert rows[3]["error"] and "expected [0], actual [1]" in rows[3]["text"], rows
    assert rows[4]["error"] and "underflow" in rows[4]["text"], rows
    assert rows[5]["text"] == "[ 42, 7 ]", rows
    runs = page.evaluate("""async () => {
        const engine = await (await import("./engine.js")).connect();
        const loaded = engine.run(": sq ( i32 -- i32 ) dup * ; test: parked T{ 4 sq -> 0 }T ;");
        const current = engine.submit("test: current T{ 4 ' sq spawn join -> 16 }T ;");
        return [loaded.error, current.text];
    }""")
    assert runs == [False, "1 passed, 0 failed"], runs
    print("PASS browser assertions, continuation, rollback and recovery")


def check_engine(page):
    results = page.evaluate("""async () => {
        const {connect} = await import("./engine.js");
        const a = await connect(), b = await connect();
        return [a.submit('"é" string'), a.submit('& swap drop'), a.submit('& len'),
                b.submit('.s'), a.run(': f ( -- i32 ) 7 ; f'), a.submit('see f'),
                a.submit(' '.repeat(65537)), a.submit('2 *')];
    }""")
    outputs = page.evaluate("""async source => {
        const engine = await (await import("./engine.js")).connect();
        return [engine.run(source), engine.inspect(), engine.submit("0 gap"),
                engine.submit("65 emit 1 0 /"), engine.submit("3 gap")].map(
                    ({output, text, error}) => [output, text, error]);
    }""", (ROOT / "examples/format.kf").read_text())
    assert outputs == [["A   B\nAB\n7 \n", "[ 7 ]", False], ["", "", False],
                       ["AB\n", "[ 7 ]", False], ["", "division by zero", True],
                       ["A   B\n", "[ 7 ]", False]], outputs
    initial, error, read, other, run, see, huge, last = results
    assert initial["stack"] == [{"type": "String", "value": '"é"'}]
    assert error["error"] and "shared borrow" in error["text"]
    assert error["stack"] == initial["stack"]
    assert read["stack"][-1] == {"type": "i32", "value": "2"}
    assert other["stack"] == []
    assert run["text"] == "[ 7 ]" and "f" in [w["name"] for w in run["words"]]
    assert "7 ;" in see["text"]
    assert huge["error"] and last["text"] == "[ 14 ]"
    print("PASS Wasm REPL sessions, UTF-8, atomic errors and dictionary")


def check_pixels(page):
    result = page.evaluate("""async () => {
        const {connect} = await import("./engine.js");
        const a = await connect(), b = await connect();
        const rgba = new Uint8ClampedArray([10,20,30,40,50,60,70,80]);
        const loaded = a.pushImage(2,1,rgba);
        const saved = a.preview();
        const original = [...saved.rgba];
        saved.rgba[0] = 9;
        rgba[0] = 8;
        const invalid = [[0,1,rgba],[2,2,rgba],[1.5,2,rgba],[2**32+2,1,rgba],
            [1025,1,new Uint8Array(4100)],[2,1,[]]];
        if (!invalid.every(args => a.pushImage(...args).error)) throw Error("invalid import");
        if (a.preview().rgba[0] !== 10 || b.preview()) throw Error("shared pixels");
        a.submit(": foo ( -- )");
        if (!a.pushImage(2,1,rgba).error || !a.inspect().continuing) throw Error("pending");
        a.submit(";");
        a.submit("&mut invert");
        const inverted = [...a.preview().rgba];
        const before = a.inspect();
        const failed = a.submit(": fresh ( -- i32 ) 1 ; &mut invert & -1 0 red");
        if (!failed.error || !failed.text.includes("bounds") ||
            JSON.stringify(a.inspect()) !== JSON.stringify(before) ||
            !a.preview().rgba.every((byte, i) => byte === inverted[i]))
            throw Error("failed edit changed the dictionary, stack or pixels");
        const big = new Uint8Array(4*1024*1024).fill(51);
        if (a.pushImage(1024,1024,big).error || a.preview().rgba.at(-1) !== 51)
            throw Error("large import");
        // Only a stack summary may change. Dictionary growth is independent of the image.
        const expected = {...before, stack: [
            ...before.stack, {type: "Image", value: "Image(1024×1024, RGBA8)"}
        ]};
        if (JSON.stringify(a.inspect()) !== JSON.stringify(expected))
            throw Error("large import changed more than the image summary");
        a.submit("drop");
        if (a.preview().rgba[0] !== 245) throw Error("lost old image");
        for (const cmd of ["clear","reset","drop"]) {
            a.run("sample");
            a.submit(cmd);
            if (a.preview() !== null) throw Error("stale image");
        }
        return [loaded.stack, saved.width, saved.height, original, inverted, [...saved.rgba]];
    }""")
    stack, width, height, pixels, inverted, copy = result
    assert stack == [{"type": "Image", "value": "Image(2×1, RGBA8)"}]
    assert (width, height) == (2, 1)
    assert pixels == [10, 20, 30, 40, 50, 60, 70, 80]
    assert inverted == [245, 235, 225, 40, 205, 195, 185, 80]
    assert copy == [9, *pixels[1:]]
    print("PASS binary import, growth, copied previews, alpha and session isolation")


def measure_edits(page):
    # Observe capacity without making the engine expose mutable memory to its clients.
    result = page.evaluate("""async () => {
        const {connect} = await import("./engine.js");
        const instantiate = WebAssembly.instantiate;
        let engine, memory;
        try {
            WebAssembly.instantiate = async (...args) => {
                const loaded = await instantiate(...args);
                memory = loaded.instance.exports.memory;
                return loaded;
            };
            engine = await connect();
        } finally {
            WebAssembly.instantiate = instantiate;
        }
        const canvas = document.createElement("canvas");
        const ctx = canvas.getContext("2d");
        const full = new Uint8Array(4 * 1024 * 1024).fill(255);
        const checked = reply => {
            if (reply.error) throw Error(reply.text);
        };
        function measure(size) {
            canvas.width = canvas.height = size;
            checked(size === 256 ? engine.run("sample") : engine.pushImage(size, size, full));
            const edits = [];
            for (let i = 0; i < 25; i++) {
                const start = performance.now();
                checked(engine.submit("&mut invert"));
                const {width, height, rgba} = engine.preview();
                ctx.putImageData(new ImageData(rgba, width, height), 0, 0);
                if (i >= 5) edits.push(performance.now() - start);
                if (rgba[0] !== (i % 2 ? 255 : 0)) throw Error("wrong red channel");
            }
            checked(engine.submit("clear"));
            return edits;
        }
        const sample = measure(256);
        const large = measure(1024);
        const capacities = [];
        for (let i = 0; i < 20; i++) {
            checked(engine.pushImage(1024, 1024, full));
            checked(engine.submit("clone"));
            if (!engine.submit("clone").error) throw Error("retention cap");
            checked(engine.submit("&mut invert"));
            if (engine.preview().rgba[0] !== 0) throw Error("copy unchanged");
            checked(engine.submit("drop"));
            if (engine.preview().rgba[0] !== 255) throw Error("original changed");
            checked(engine.submit("clear"));
            if (engine.preview() !== null) throw Error("image retained after clear");
            capacities.push(memory.buffer.byteLength);
        }
        return {sample, large, capacities};
    }""")
    for name in ["sample", "large"]:
        print(f"{name} median edit with preview over 20 runs: {median(result[name]):.2f} ms")
    capacities = result["capacities"]
    print(f"PASS 20 release cycles, Wasm capacity {min(capacities)} to {max(capacities)} bytes")


def check_parity(page):
    compiler = build_compiler()
    for endless in ("BEGIN 0 UNTIL", "BEGIN 1 WHILE REPEAT"):
        trial = subprocess.run([compiler, "repl"], input=f"77\n{endless}\n1+\n",
                               capture_output=True, text=True, check=True, timeout=5)
        assert trial.stderr.strip() == "instruction budget exceeded", trial
        assert trial.stdout == "[ 77 ]\n[ 78 ]\n", trial
    print("PASS terminal loop budget and recovery")
    with tempfile.TemporaryDirectory(prefix="kforth-repl-") as work:
        for name, answer, calls in CASES:
            path = ROOT / name
            source = path.read_text(encoding="utf-8")
            exe = run([compiler, "build", path, *library_args(name)], work, "native build", timeout=120).decode().strip()
            assert run([exe], work, "native execution") == f"{answer}\n".encode()
            expressions = [" ".join([*map(str, args), word]) for word, args, _ in calls]
            expected = [f"[ {n} ]" for n in [answer, *(n for _, _, n in calls)]]
            command = source + "\nmain\n" + "".join(f"clear\n{expr}\n" for expr in expressions)
            terminal = subprocess.run([compiler, "repl", *library_args(name)], cwd=work, input=command, text=True,
                                      capture_output=True, check=True, timeout=10)
            assert not terminal.stderr, terminal.stderr
            actual = [s for s in terminal.stdout.splitlines() if s not in ("ok", "[ ]")]
            # Loading source into the terminal also executes each inline test definition.
            test_counts = {"tests/fixtures/byte-span.kf": [11], "examples/ranges.kf": [5, 7, 8]}
            reports = [f"{n} passed, 0 failed" for n in test_counts.get(name, [])]
            assert actual == reports + expected, (name, actual, reports + expected)
            results = page.evaluate("""async ([source, calls, libraries]) => {
                const engine = await (await import("./engine.js")).connect();
                const out = [engine.run(source, libraries)];
                for (const call of calls) {
                    engine.submit("clear");
                    out.push(engine.submit(call));
                }
                return out.map(reply => reply.text);
            }""", [source, expressions, [p.read_text() for p in library_files(name)]])
            assert results == expected, (name, results, expected)
            print(f"PASS compiled program and both REPLs agree for {name}: {results}")

        source = (ROOT / "tests/fixtures/task-failure.kf").read_text()
        probes = ["0 risky", "excess", "blocked", "closed", "65 limit"]
        failures = ["division by zero", "instruction budget", "deadlock", "closed", "task limit"]
        expressions = [*probes, "current", "3 risky", "current"]
        terminal = subprocess.run([compiler, "repl"], input=source + "\n".join(expressions) + "\n",
                                  text=True, capture_output=True, check=True, timeout=20)
        assert terminal.stdout.endswith("[ 3 ]\n[ 3, 4 ]\n[ 3, 4, 7 ]\n"), terminal
        assert all(error in terminal.stderr for error in failures), terminal
        replies = page.evaluate("""async ([source, expressions]) => {
            const engine = await (await import("./engine.js")).connect();
            engine.submit(source);
            return expressions.map(x => engine.submit(x).text);
        }""", [source, expressions])
        assert all(err in reply for err, reply in zip(failures, replies)), replies
        assert replies[-3:] == ["[ 3 ]", "[ 3, 4 ]", "[ 3, 4, 7 ]"], replies
        print("PASS terminal and browser task faults, limits, closure and clean recovery")
        source = (ROOT / "examples/dispatch.kf").read_text()
        commands = source + "\nsee add-42\nsee add-2\n10 make adder ADD-42\nsee add-42\n1 dispatch 0 dispatch\n"
        result = subprocess.run([compiler, "repl"], cwd=work, input=commands,
                                check=True, text=True, capture_output=True, timeout=10)
        assert "duplicate" in result.stderr and result.stdout.count("Captured 42") == 2
        assert "Captured 2" in result.stdout and result.stdout.endswith("[ 43, 3 ]\n")
        print("PASS terminal generated word origins and rollback")

        result = subprocess.run([compiler, "repl"], input='"abc" string\n&mut swap & crc32\n& crc32 nip\n',
                                cwd=work, check=True, text=True, capture_output=True, timeout=10)
        assert "exclusive borrow" in result.stderr and result.stdout.endswith("[ 891568578 ]\n"), result
        print("PASS terminal checksum conflict and recovery")

        source = (ROOT / "tests/fixtures/output-trap.kf").read_text()
        inputs = ["2 fail", "0 fail", "4 fail"]
        terminal = subprocess.run([compiler, "repl"], cwd=work, check=True, capture_output=True,
                                  input=(source + "".join(f"{expr}\n.s\n" for expr in inputs)).encode(),
                                  timeout=10)
        assert terminal.stdout == b"ok\nok\nA[ 4 ]\n[ 4 ]\nA[ 4, 2 ]\n", terminal
        assert terminal.stderr == b"division by zero\n", terminal
        replies = page.evaluate("""async ([source, inputs]) => {
            const engine = await (await import("./engine.js")).connect();
            engine.submit(source);
            return inputs.map(expr => {
                const r = engine.submit(expr);
                return [r.output, r.text, r.stack.map(v => v.value)];
            });
        }""", [source, inputs])
        assert replies == [["A", "[ 4 ]", ["4"]], ["", "division by zero", ["4"]],
                           ["A", "[ 4, 2 ]", ["4", "2"]]], replies
        print("PASS terminal and browser output, rollback and retry")

        ui = page.evaluate("""async source => {
            const {connect} = await import("./engine.js");
            const bare = await connect(), enabled = await connect(() => [true, true, true]);
            return [bare.run(source).text, enabled.run(source).text];
        }""", (ROOT / INVENTORY["interactive"]).read_text())
        assert ui == ["button unavailable in this host", "[ 42 ]"], ui
        print("PASS compiled UI exclusion runs in the interactive browser")

        for name, reason in INVENTORY["rejected"].items():
            path = ROOT / "tests" / "fixtures" / f"{name}.kf"
            error = subprocess.run([compiler, "check", path], cwd=work, text=True,
                                   capture_output=True, timeout=10)
            assert error.returncode == 1 and not error.stdout
            source = path.read_text(encoding="utf-8")
            terminal = subprocess.run([compiler, "repl"], input=source, cwd=work, text=True,
                                      capture_output=True, check=True, timeout=10)
            assert error.stderr.startswith(f"{path}:{reason}"), error
            diagnostic = error.stderr.replace(str(path), "input")
            if name == "bad-private":
                # The terminal has already committed Box and use: as separate submissions.
                diagnostic = diagnostic.replace("input:5:21:", "input:1:21:")
            assert terminal.stderr == diagnostic, (name, terminal, diagnostic)
            reply = page.evaluate("""async source => {
                const engine = await (await import("./engine.js")).connect();
                engine.submit("42");
                return engine.run(source);
            }""", source)
            assert reply["error"] and reply["text"] == error.stderr.strip().replace(str(path), "editor")
            assert reply["stack"] == [{"type": "i32", "value": "42"}]
            print(f"PASS compiler, terminal and browser diagnostics for {name}")


def check_stack_words(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    page.wait_for_selector('#status[data-state="ready"]')
    press("#examples")
    press('#choices button:text-is("Stack words")')
    press("#run")
    assert page.locator("#stack .value").all_inner_texts() == ["3", "12", "4", "3"]
    assert page.locator("#highlight .comment").count() >= 2
    assert page.locator("#highlight .signature").first.inner_text() == "("
    page.locator("#search").fill("PACK-PAIR")
    assert page.locator("#words summary").count() == 1
    page.locator("#command").fill("ReSeT")
    press("#prompt button")
    assert not page.locator("#search").input_value()
    assert "Pack-Pair" not in page.locator("#words").inner_text()
    editor = page.locator("#source")
    source = '( skip " ;\nthis too ) "X ( ) \\ Y" \\ skip\n  1 2 OVER'
    editor.fill(source)
    assert page.locator("#highlight .string").inner_text() == '"X ( ) \\ Y"'
    assert page.locator("#highlight .line").all_text_contents() == source.splitlines()
    press("#run")
    assert page.locator("#stack .value").all_inner_texts() == ["1", "2", "1", r'"X ( ) \\ Y"']
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    press("#reset")
    print("PASS Phase 6A stack words, colors, names and reset", "touch" if touch else "desktop")


def check_numbers(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    page.wait_for_selector('#status[data-state="ready"]')
    press("#examples")
    press('#choices button:text-is("Numbers and flags")')
    press("#run")
    stack = page.locator("#stack .value")
    assert page.locator("#source").evaluate("e => e.scrollWidth <= e.clientWidth")
    keywords = page.locator("#highlight .keyword").all_inner_texts()
    assert {"WITHIN", "AND", "/MOD", "SWAP", "DUP"} <= set(keywords), keywords
    assert stack.all_inner_texts() == ["255", "5", "2"]
    page.locator("#search").fill("INVERT")
    effect = page.locator("#words summary").inner_text()
    assert "i32 -- i32" in effect and "&mut Image --" in effect
    for source, message in [(": lost ( -- ) ; 0 /mod", "division by zero"),
                            ("32 rshift", "shift count"), ("see lost", "unknown word")]:
        page.locator("#command").fill(source)
        press("#prompt button")
        assert message in page.locator("#log pre").last.inner_text()
        assert stack.all_inner_texts() == ["255", "5", "2"]
    page.locator("#command").fill("9 brightness 10 brightness")
    press("#prompt button")
    assert stack.all_inner_texts() == ["0", "255", "255", "5", "2"]
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    press("#reset")
    print("PASS timer, dictionary, fault recovery and flag boundaries", "touch" if touch else "desktop")


def check_conditionals(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    def submit(line):
        prompt.fill(line)
        press("#prompt button")

    page.wait_for_selector('#status[data-state="ready"]')
    prompt = page.locator("#command")
    editor = page.locator("#source")
    stack = page.locator("#stack .value")
    last = page.locator("#log pre").last
    press("#examples")
    press('#choices button:text-is("Guarded division")')
    press("#run")
    assert editor.evaluate("e => e.scrollWidth <= e.clientWidth")
    assert {"IF", "ELSE", "THEN"} <= set(page.locator("#highlight .keyword").all_inner_texts())
    assert stack.all_inner_texts() == ["-20", "25", "0"]
    submit("see share")
    assert "100 swap /" in last.inner_text()
    submit("see IF")
    assert "nonzero" in last.inner_text()
    submit("0 IF")
    assert page.locator("#prefix").inner_text() == "..."
    assert "Continue" in prompt.get_attribute("placeholder")
    assert page.locator("#open-image").is_disabled()
    submit("1 0 / ELSE")
    submit("8 THEN")
    assert stack.all_inner_texts() == ["8", "-20", "25", "0"]
    submit(": lost ( Image i32 -- Image ) IF & THEN ;")
    assert "live loans" in last.inner_text() and "borrow starts" in last.inner_text()
    submit("see lost")
    assert "unknown word" in last.inner_text()
    submit("2 IF 1 0 / ELSE 42 THEN")
    assert "division by zero" in last.inner_text()
    assert stack.all_inner_texts() == ["8", "-20", "25", "0"]
    editor.fill('1 iF "THEN" ( ELSE ) eLsE "x" ThEn')
    assert page.locator("#highlight .keyword").all_inner_texts() == ["iF", "eLsE", "ThEn"]
    press("#run")
    assert stack.all_inner_texts() == ['"THEN"']
    for depth in [32, 33]:
        editor.fill("1 IF " * depth + "42 " + "ELSE 0 THEN " * depth)
        press("#run")
        if depth == 33:
            assert "nesting" in last.inner_text()
        assert stack.all_inner_texts() == ["42"]
    submit("1 IF")
    press("#reset")
    assert not stack.count() and page.locator("#prefix").inner_text() != "..."
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    print("PASS conditional selection, continuation, joins and nesting", "touch" if touch else "desktop")


def check_libraries(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    def submit(text):
        page.locator("#command").fill(text)
        press("#prompt button")
        return page.locator("#log pre").last.inner_text()

    page.wait_for_selector('#status[data-state="ready"]')
    press("#reset")
    press("#examples")
    press('#choices button:text-is("Modules and libraries")')
    assert page.locator("#libraries").inner_text() == "Libraries · 3"
    press("#run")
    assert page.locator("#stack .value").all_inner_texts() == ["20"]
    assert "ambiguous" in submit("4 scale")
    assert "private" in submit("' Double::factor")
    assert "Double::scale" in submit("4 ' Double::scale")
    press("#libraries")
    assert page.locator("#library-list summary").count() == 3
    page.locator("#library-list summary").first.click()
    assert "module: Base" in page.locator("#library-list pre").first.inner_text()
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    press("#clear-libs")
    press("#close-libs")
    press("#run")
    assert "root -> Double" in page.locator("#log pre").last.inner_text()
    assert submit("execute") == "[ 20, 8 ]"
    press("#libraries")
    page.locator("#library-input").set_input_files(library_files("examples/library/combined.kf"))
    page.wait_for_function("document.querySelector('#library-list').children.length === 3")
    press("#close-libs")
    page.locator("#upload").set_input_files(ROOT / "examples/library/difference.kf")
    page.get_by_text("difference.kf", exact=True).wait_for()
    press("#run")
    assert page.locator("#stack .value").all_inner_texts() == ["4"]
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    press("#examples")
    press('#choices button:text-is("Getting started")')
    assert page.locator("#libraries").inner_text() == "Libraries"
    press("#reset")
    print("PASS shared files, failed import, saved token and second caller", "touch" if touch else "desktop")


def check_library_engine(page):
    results = page.evaluate("""async () => {
        const engine = await (await import("./engine.js")).connect();
        const old = engine.submit(": inc ( i32 -- i32 ) 1+ ; 41 ' inc");
        const cycle = engine.run("0", ["module: B use: A ;module", "module: A use: B ;module"]);
        const duplicate = engine.run("0", ["module: A ;module", "module: a ;module"]);
        const missing = engine.run("0", ["module: A use: B ;module"]);
        const long = engine.run("0", ["module: Long ;module" + " ".repeat(65536)]);
        return [old, cycle, duplicate, missing, long, engine.submit("execute")];
    }""")
    for result, expected in zip(results[1:-1], ["A -> B -> A", "duplicate module", "A -> B", "64 KiB"], strict=True):
        assert result["error"] and expected in result["text"], result["text"]
        assert result["stack"] == results[0]["stack"]
    assert results[-1]["text"] == "[ 42 ]"
    print("PASS Wasm library graph diagnostics and recovery")


def check_generics(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    def submit(line):
        page.locator("#command").fill(line)
        press("#prompt button")
        return page.locator("#log pre").last.text_content()

    page.wait_for_selector('#status[data-state="ready"]')
    press("#reset")
    press("#examples")
    press('#choices button:text-is("Records and generics")')
    press("#run")
    assert page.locator("#stack .value").all_text_contents() == ["42"]
    assert page.locator("#source").evaluate("e => e.scrollWidth <= e.clientWidth")
    assert {"record:", "generic:"} <= set(page.locator("#highlight .keyword").all_text_contents())
    assert not page.locator("#highlight .comment").count()
    info = submit("see keep")
    assert "i32 -- i32" in info and "Label -- Label" in info, info
    page.locator("#search").fill("keep")
    assert "Generic" in page.locator("#words summary").inner_text()
    press("#words summary")
    assert "Label -- Label" in page.locator("#words pre").text_content()
    assert 'Label("hi")' in submit('"hi" string Label keep')
    assert "owned Label" in submit("dup")
    assert "unknown field" in submit("Label.missing")
    assert submit("Label.text & len nip") == "[ 42, 2 ]"
    assert "Label -- String" in submit("see Label.text")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    press("#reset")
    print("PASS records, generic effects and rollback", "touch" if touch else "desktop")


def check_metaprogramming(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    def submit(line):
        page.locator("#command").fill(line)
        press("#prompt button")
        return page.locator("#log pre").last.text_content()

    page.wait_for_selector('#status[data-state="ready"]')
    press("#reset")
    press("#examples")
    press('#choices button:text-is("Compile-time code")')
    press("#run")
    assert page.locator("#stack .value").all_text_contents() == ["42"]
    assert page.locator("#source").evaluate("e => e.scrollWidth <= e.clientWidth")
    assert {"compiler:", "postpone", "splice", "captures(", "code(", "{", "}"} <= set(
        page.locator("#highlight .keyword").all_text_contents())
    assert not page.locator("#highlight .comment").count()
    assert "n=20" in submit("see lift") and "step=code" in submit("see lift")
    page.locator("#search").fill("double!")
    assert "Compiler" in page.locator("#words summary").inner_text()
    press("#words summary")
    assert "postpone dup" in page.locator("#words pre").text_content()
    assert "compiler word" in submit("1 double!")
    submit("1 ' lift")
    assert "generating `bad`" in submit("[ 3 { drop } ] make boost bad")
    assert submit("execute") == "[ 42, 42 ]"
    assert "unknown" in submit("see bad")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    press("#reset")
    print("PASS compile-time code, syntax, inspection and rollback", "touch" if touch else "desktop")


def check_checksum(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    def submit(text):
        page.locator("#command").fill(text)
        press("#prompt button")
        return page.locator("#log pre").last.text_content()

    page.wait_for_selector('#status[data-state="ready"]')
    press("#reset")
    press("#examples")
    press('#choices button:text-is("Checksums")')
    press("#run")
    assert page.locator("#source").evaluate("e => e.scrollWidth <= e.clientWidth")
    stack = page.locator("#stack .value")
    assert stack.all_text_contents() == ["9", '"123456789"', str(ASCII)]
    page.locator("#search").fill("CRC32")
    assert "&String -- i32" in page.locator("#words summary").inner_text()
    press("#words summary")
    assert "UTF-8" in page.locator("#words p").inner_text()
    assert "CRC-32/ISO-HDLC" in submit("see crc32")
    submit("drop")
    for bad, reason in [("crc32", "&String"), ("&mut swap & crc32", "exclusive borrow")]:
        assert reason in submit(bad)
        assert stack.all_text_contents() == ['"123456789"', str(ASCII)]
    assert submit("& crc32 nip") == f"[ {ASCII}, {ASCII} ]"
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    press("#reset")
    print("PASS checksum example, contract, conflicts and reuse", "touch" if touch else "desktop")


def check_dictionary(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    def submit(text):
        page.locator("#command").fill(text)
        press("#prompt button")
        return page.locator("#log pre").last.text_content()

    page.wait_for_selector('#status[data-state="ready"]')
    press("#reset")
    press("#examples")
    press('#choices button:text-is("Defining words")')
    press("#run")
    assert page.locator("#source").evaluate("e => e.scrollWidth <= e.clientWidth")
    assert {"define:", "param", "[", "]", "make", "'", "execute"} <= set(
        page.locator("#highlight .keyword").all_text_contents())
    assert page.locator("#stack .value").all_text_contents() == ["3", "43"]
    page.locator("#search").fill("ADD-42")
    assert "Generated" in page.locator("#words summary").inner_text()
    press("#words summary")
    old = page.locator("#words pre").text_content()
    assert all(s in old for s in ["adder at 1:9", "Captured 42", "[ 6 7 * ]", "i32 -- i32"]), old
    assert "duplicate" in submit("10 make adder ADD-42")
    assert page.locator("#words pre").text_content() == old
    assert old == submit("see add-42")
    assert "Captured 2" in submit("see add-2")
    press("#clear")
    assert "add-42 [generated]" in submit("words")
    assert submit("1 ' add-42") == "[ 1, ' add-42 ( i32 -- i32 ) ]"
    assert "while generating" in submit("[ 1 0 / ] make adder bad")
    assert submit("execute") == "[ 43 ]"
    assert "token effects differ" in submit(": empty ( -- ) ; 1 IF ' add-42 ELSE ' empty THEN execute")
    page.locator("#source").fill(": broken ( -- ) 42 execute ;")
    press("#run")
    assert old == submit("see add-42")
    assert submit("0 dispatch") == "[ 43, 3 ]"
    page.locator("#source").fill("1")
    press("#run")
    assert "unknown word" in submit("see add-42")
    submit(": same ( -- i32 ) 3 ; ' same")
    press("#reset")
    assert "unknown word" in submit("see same")
    assert "execution token" in submit("execute")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    press("#reset")
    print("PASS generated word origins, token effects and staging rollback", "touch" if touch else "desktop")


def check_storage_engine(page):
    page.evaluate("""async () => {
        const {connect} = await import("./engine.js");
        const a = await connect(), b = await connect();
        for (let round = 0; round < 16; round++) {
            const reply = a.submit("1048576 buffer: one 1048576 buffer: two");
            const view = reply.storage[0];
            if (reply.error || view.length !== 1048576 || view.preview.length !== 16)
                throw Error("preview length");
            view.preview[0] = 55;
            if (a.inspect().storage[0].preview[0] !== 0 || b.inspect().storage.length)
                throw Error("shared storage");
            if (a.submit("one take-buffer &mut 0 9 b!").error || !a.submit("1 buffer").error)
                throw Error("retained budget");
            if (a.submit("one !").storage[0].preview[0] !== 9 || a.submit("reset").storage.length)
                throw Error("storage lifetime");
        }
    }""")
    print("PASS isolated, bounded, copied storage snapshots over 16 full-budget cycles")


def check_storage(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    def submit(text):
        page.locator("#command").fill(text)
        press("#prompt button")

    page.wait_for_selector('#status[data-state="ready"]')
    press("#reset")
    press("#examples")
    press('#choices button:text-is("Cells and buffers")')
    press("#run")
    pane = page.locator("#storage")
    assert page.locator("#source").evaluate("e => e.scrollWidth <= e.clientWidth")
    assert {"constant", "variable", "buffer:", "b!", "b@"} <= set(page.locator("#highlight .keyword").all_inner_texts())
    assert page.locator("#stack .value").all_text_contents() == ["10"]
    saved = pane.inner_text()
    assert all(part in saved for part in ["count", "sum", "10", "data", "4 bytes", "1 2 3 4"]), saved
    submit("99 sum ! data take-buffer &mut 3 99 b! &mut 4 1 b! data !")
    assert "buffer index" in page.locator("#log .error").last.text_content()
    assert saved == pane.inner_text()
    submit("data take-buffer")
    assert "vacant" in pane.inner_text() and "1 2 3 4" in pane.inner_text()
    submit("data !")
    press("#clear")
    assert saved == pane.inner_text()
    submit("see data")
    assert "4 buffer: data" in page.locator("#log pre").last.text_content()
    page.locator("#source").fill("1 buffer: temp temp take-buffer & 1 b@")
    press("#run")
    assert saved == pane.inner_text()
    press("#reset")
    assert "No storage" in pane.text_content() and not pane.locator(".slot").count()
    submit("1048576 buffer: block")
    assert "1048576 bytes" in pane.inner_text() and "…" in pane.inner_text()
    assert pane.evaluate("e => e.scrollWidth <= e.clientWidth")
    press("#reset")
    press("#examples")
    press('#choices button:text-is("Cells and buffers")')
    press("#run")
    assert pane.inner_text() == saved
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    press("#reset")
    print("PASS cells, checksum, failed edit, clear, reset and reload", "touch" if touch else "desktop")


def check_formatting(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    def submit(source):
        page.locator("#command").fill(source)
        press("#prompt button")

    page.wait_for_selector('#status[data-state="ready"]')
    press("#reset")
    press("#examples")
    press('#choices button:text-is("Console output")')
    press("#run")
    output = page.locator("#log .output")
    assert output.all_text_contents() == ["A   B\nAB\n7 \n"]
    assert page.locator("#stack .value").all_text_contents() == ["7"]
    assert page.locator("#source").evaluate("e => e.scrollWidth <= e.clientWidth")
    assert {"spaces", "emit", ".", "cr"} <= set(page.locator("#highlight .keyword").all_text_contents())
    page.locator("#search").fill("spaces")
    press("#words summary")
    definition = page.locator("#words pre").text_content()
    assert "standard.kf" in definition and "BEGIN" in definition
    submit("3 gap")
    assert output.last.text_content() == "A   B\n"
    submit(": spaces ( i32 -- ) drop ;")
    assert "standard library word" in page.locator("#log .error").last.inner_text()
    assert output.count() == 2
    press("#reset")
    submit("see SPACES")
    assert page.locator("#log pre").last.text_content() == definition
    submit("65 emit 0 spaces 66 emit cr")
    assert output.all_text_contents() == ["AB\n"]
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    press("#reset")
    print("PASS library, spacing, dictionary and reset", "touch" if touch else "desktop")


def check_output(page, touch=False):
    def submit(source):
        page.locator("#command").fill(source)
        button = page.locator("#prompt button")
        button.tap() if touch else button.click()

    page.wait_for_selector('#status[data-state="ready"]')
    submit("reset")
    submit("99 65 emit 1 0 /")
    outputs = page.locator("#log .output")
    assert not outputs.count() and "division by zero" in page.locator("#log .error").last.inner_text()
    submit("99 65 emit cr")
    assert outputs.all_text_contents() == ["A\n"]
    assert page.locator("#stack .value").all_inner_texts() == ["99"]
    submit("60 emit 98 emit 62 emit 128578 emit -7 . cr")
    assert outputs.all_text_contents() == ["A\n", "<b>🙂-7 \n"]
    assert not outputs.locator("b").count()
    submit("8192 BEGIN 65 emit 1- dup 0= UNTIL drop")
    assert outputs.last.text_content() == "A" * 8192
    submit("65 emit 55296 emit")
    assert outputs.count() == 3 and "Unicode scalar" in page.locator("#log .error").last.inner_text()
    submit(".s")
    assert outputs.count() == 3
    submit("reset")
    print("PASS plain text, byte limit and failed output", "touch" if touch else "desktop")


def check_loops(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    def submit(text):
        page.locator("#command").fill(text)
        press("#prompt button")

    page.wait_for_selector('#status[data-state="ready"]')
    stack = page.locator("#stack .value")
    editor = page.locator("#source")
    last = page.locator("#log pre").last
    press("#examples")
    assert page.locator("#choices").evaluate(
        "menu => menu.getBoundingClientRect().bottom <= menu.closest('section').getBoundingClientRect().bottom"
    ), "the examples menu is clipped"
    press('#choices button:text-is("Loops and sums")')
    press("#run")
    assert editor.evaluate("e => e.scrollWidth <= e.clientWidth")
    assert {"BEGIN", "WHILE", "REPEAT", ">R", "R>"} <= set(page.locator("#highlight .keyword").all_inner_texts())
    assert stack.all_inner_texts() == ["10", "1", "0"]
    submit("see R@")
    assert "Copy" in last.inner_text()
    submit("77 0 sum-to 1 sum-to 4 sum-to")
    original = ["10", "1", "0", "77", "10", "1", "0"]
    assert stack.all_inner_texts() == original
    submit("3 BEGIN")
    assert page.locator("#prefix").inner_text() == "..." and page.locator("#clear").is_disabled()
    assert stack.all_inner_texts() == original
    submit("1- dup 0= UNTIL")
    assert stack.all_inner_texts() == ["0", *original]
    submit("drop")
    submit(": lost ( -- ) 7 >R ;")
    assert "unbalanced return stack" in last.inner_text()
    submit("see lost")
    assert "unknown word" in last.inner_text()
    submit("BEGIN 1 WHILE REPEAT")
    assert "instruction budget" in last.inner_text()
    assert stack.all_inner_texts() == original
    submit("3 sum-to")
    assert stack.all_inner_texts() == ["6", *original]
    editor.fill('1 >R bEgIn R@ drop 2 UnTiL R>')
    assert {"bEgIn", "R@", "UnTiL"} <= set(page.locator("#highlight .keyword").all_inner_texts())
    press("#run")
    assert stack.all_inner_texts() == ["1"]
    editor.fill("BEGIN " * 32 + "2 UNTIL " * 32 + "88")
    press("#run")
    assert stack.all_inner_texts() == ["88"]
    submit("BEGIN")
    press("#reset")
    assert page.locator("#prefix").inner_text() != "..." and not stack.count()
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    print("PASS loop example, saved values and budget recovery", "touch" if touch else "desktop")


def check_playground(page):
    page.wait_for_selector('#status[data-state="ready"]')
    editor = page.locator("#source")
    prompt = page.locator("#command")
    stack = page.locator("#stack")
    assert "square" in editor.input_value()
    page.locator("#run").click()
    assert "49" in stack.inner_text() and "Hello" in stack.inner_text()
    page.locator("#search").fill("square")
    page.locator("#words summary").click()
    assert "dup *" in page.locator("#words").inner_text()
    page.locator("#search").fill("")
    page.locator("#clear").click()
    for command in ["7 square", '"é" string', '& swap drop']:
        prompt.fill(command)
        prompt.press("Enter")
    assert "shared borrow" in page.locator("#log").inner_text()
    assert "49" in stack.inner_text() and "é" in stack.inner_text()
    prompt.press("ArrowUp")
    assert prompt.input_value() == "& swap drop"
    prompt.fill("& len")
    prompt.press("Enter")
    assert page.locator("#stack .value").first.inner_text() == "2"
    editor.fill("1 +")
    editor.press("Control+Enter")
    assert "underflow" in page.locator("#log").inner_text()
    assert "é" in stack.inner_text()
    page.locator("#reset").click()
    assert "empty" in stack.inner_text().lower()
    assert "square" not in page.locator("#words").inner_text()
    for command in [": x ( -- i32 )", "7 ;", "x"]:
        prompt.fill(command)
        prompt.press("Enter")
    assert "7" in stack.inner_text()
    prompt.fill('"<img src=x onerror=alert(1)>" string')
    prompt.press("Enter")
    assert not page.locator("#log img, #stack img").count()
    page.set_viewport_size({"width": 390, "height": 844})
    page.locator("#examples").click()
    page.get_by_role("button", name="Arithmetic").click()
    page.locator("#run").click()
    assert "49" in stack.inner_text()
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.locator("#guide").click()
    assert page.locator('dialog[aria-labelledby="title"]').is_visible()
    page.keyboard.press("Escape")
    print("PASS editor, dictionary, console, history, errors, safe text, reset and mobile")


def check_image_ui(page, touch=False):
    def press(selector):
        button = page.locator(selector)
        button.tap() if touch else button.click()

    def submit(text):
        page.locator("#command").fill(text)
        press("#prompt button")

    def pixel():
        return page.eval_on_selector("#canvas", "c => [...c.getContext('2d').getImageData(0,0,1,1).data]")

    press("#examples")
    press('#choices button:text-is("Image studio")')
    press("#run")
    assert pixel() == [255, 0, 0, 255]
    assert page.locator("#canvas").is_visible()
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    press('[data-word="grayscale"]')
    assert pixel() == [77, 77, 77, 255]
    submit("& 0 0 red")
    assert page.locator("#stack .value").first.inner_text() == "77"
    assert pixel()[0] == 77
    submit("drop negative")
    assert pixel()[0] == 178
    stack = page.locator("#stack").inner_text()
    for command in ["dup", ": fresh ( -- i32 ) 1 ; &mut invert & -1 0 red"]:
        submit(command)
        assert pixel()[0] == 178 and page.locator("#stack").inner_text() == stack
        assert "fresh" not in page.locator("#words").inner_text()
    press('[data-word="clone"]')
    press('[data-word="&mut invert"]')
    assert pixel()[0] == 77
    press('[data-word="drop"]')
    assert pixel()[0] == 178
    press("#clear")
    assert not page.locator("#canvas").is_visible()
    press("#sample")
    assert pixel()[0] == 255
    page.locator("#source").fill("42")
    press("#run")
    assert not page.locator("#canvas").is_visible()
    press("#reset")
    print("PASS image starter, canvas, rollback and controls", "touch" if touch else "desktop")


def check_picker(page):
    requests = []
    page.on("request", lambda req: requests.append(req.url))
    page.evaluate("""async () => {
        const c = document.createElement("canvas");
        c.width = 2048; c.height = 10;
        c.getContext("2d").fillStyle = "#703020";
        c.getContext("2d").fillRect(0,0,c.width,c.height);
        window.selectFile = async (type, rotate = false) => {
            let blob = await new Promise(resolve => c.toBlob(resolve,type));
            if (rotate) {
                // EXIF orientation 6 rotates the JPEG 90 degrees clockwise.
                const exif = new Uint8Array([
                    255,225,0,34,69,120,105,102,0,0,73,73,42,0,8,0,0,0,
                    1,0,18,1,3,0,1,0,0,0,6,0,0,0,0,0,0,0
                ]);
                blob = new Blob([blob.slice(0,2), exif, blob.slice(2)], {type});
            }
            const transfer = new DataTransfer();
            transfer.items.add(new File([blob],"local",{type}));
            const input = document.querySelector("#picture");
            input.files = transfer.files;
            input.dispatchEvent(new Event("change"));
        };
    }""")
    with page.expect_file_chooser() as chooser:
        page.locator("#open-image").click()
    chooser.value.set_files([])
    assert page.locator("#depth").inner_text() == "0"
    for count, kind in enumerate(["image/png", "image/jpeg"], 1):
        page.evaluate("selectFile('" + kind + "')")
        page.wait_for_function("n => document.querySelector('#depth').textContent == n", arg=count)
        assert "1024×5" in page.locator("#stack").inner_text()
        red = page.eval_on_selector("#canvas", "c => c.getContext('2d').getImageData(0,0,1,1).data[0]")
        assert abs(red - 112) <= 2
    page.evaluate("selectFile('image/jpeg', true)")
    page.wait_for_function("document.querySelector('#depth').textContent === '3'")
    assert "5×1024" in page.locator("#stack .value").first.inner_text()
    input_file = page.locator("#picture")
    header = bytes.fromhex("89504e470d0a1a0a0000000d49484452")
    with tempfile.TemporaryDirectory(prefix="kforth-picker-") as tmp:
        path = Path(tmp) / "bad.png"
        for data, message in [(b"", "empty"), (b"GIF89a", "PNG or JPEG"),
                              (header + (5000).to_bytes(4, 'big') * 2, "16 megapixels"),
                              (b"\xff\xd8\xff\xc0", "Invalid"), (bytes(8388609), "8 MiB")]:
            path.write_bytes(data)
            input_file.set_input_files(path)
            page.locator("#log .error").last.filter(has_text=message).wait_for()
            assert page.locator("#depth").inner_text() == "3"
    page.evaluate("""() => {
        const decode = window.createImageBitmap;
        window.createImageBitmap = async (...args) => {
            const bitmap = await decode(...args);
            window.createImageBitmap = decode;
            await new Promise(resolve => window.resumeDecode = resolve);
            const close = bitmap.close.bind(bitmap);
            bitmap.close = () => { close(); window.closedBitmap = true; };
            return bitmap;
        };
    }""")
    page.evaluate("selectFile('image/png')")
    page.wait_for_function("!!window.resumeDecode")
    page.locator("#reset").click()
    page.evaluate("resumeDecode()")
    page.wait_for_function("!!window.closedBitmap")
    assert page.locator("#depth").inner_text() == "0"
    assert not page.locator("#canvas").is_visible()
    assert not requests, requests
    print("PASS local PNG/JPEG, resize, limits, cancel, late decoder release and zero requests")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--compiler-offline", action="store_true", help="only the offline compiler workflows and controls")
    args = parser.parse_args()
    subprocess.run([sys.executable, "web/build.py"], cwd=ROOT, check=True)
    serve = partial(Static, directory=ROOT / "target" / "playground")
    with ThreadingHTTPServer(("127.0.0.1", 0), serve) as server, sync_playwright() as pw:
        Thread(target=server.serve_forever, daemon=True).start()
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
        try:
            print("Chromium", browser.version)
            base = f"http://127.0.0.1:{server.server_port}/"
            check_compiler_offline(browser, base)
            if args.compiler_offline:
                return
            page = browser.new_page()
            page.set_default_timeout(5000)
            page.goto(base)
            imports = page.evaluate("""async () => {
                const bytes = await (await fetch("./kforth.wasm")).arrayBuffer();
                return WebAssembly.Module.imports(await WebAssembly.compile(bytes));
            }""")
            assert imports == [], imports
            check_bundles(browser)
            check_compiler(browser)
            check_compile_order(browser)
            check_compiler_workers(browser)
            check_compiler_exports(browser)
            check_compile_editor(page)
            check_controls(browser)
            check_pending_click(browser)
            check_graphics(browser)
            check_workers(browser)
            check_library_engine(page)
            check_libraries(page)
            check_generics(page)
            check_metaprogramming(page)
            check_checksum(page)
            check_dictionary(page)
            check_storage(page)
            check_formatting(page)
            check_output(page)
            check_loops(page)
            check_conditionals(page)
            check_numbers(page)
            check_stack_words(page)
            check_image_ui(page)
            check_picker(page)
            page.reload()
            check_storage_engine(page)
            check_engine(page)
            check_assertions(page)
            check_pixels(page)
            measure_edits(page)
            check_parity(page)
            check_playground(page)
            # A pristine origin with no base URL, cache or network access.
            standalone = (ROOT / "target" / "kforth.html").read_text(encoding="utf-8")
            page = browser.new_page(offline=True)
            page.set_default_timeout(5000)
            page.set_content(standalone)
            page.wait_for_selector('#status[data-state="ready"]')
            check_image_ui(page)
            page.close()
            page = browser.new_page(offline=True, has_touch=True, is_mobile=True,
                                    viewport={"width": 390, "height": 844})
            page.set_default_timeout(5000)
            page.set_content(standalone)
            page.wait_for_selector('#status[data-state="ready"]')
            check_compile_editor(page, touch=True)
            check_libraries(page, touch=True)
            check_generics(page, touch=True)
            check_metaprogramming(page, touch=True)
            check_checksum(page, touch=True)
            check_dictionary(page, touch=True)
            check_storage(page, touch=True)
            check_formatting(page, touch=True)
            check_output(page, touch=True)
            check_loops(page, touch=True)
            check_conditionals(page, touch=True)
            check_numbers(page, touch=True)
            check_stack_words(page, touch=True)
            check_image_ui(page, touch=True)
            check_picker(page)
            page.locator("#upload").set_input_files(ROOT / "examples" / "text.kf")
            page.get_by_text("text.kf", exact=True).wait_for()
            page.locator("#run").click()
            assert page.locator("#stack .value").inner_text() == "4"
            with page.expect_download() as download:
                page.locator("#save").click()
            assert download.value.path().read_text() == (ROOT / "examples" / "text.kf").read_text()
            print("PASS standalone HTML with network disabled and local .kf round trip")
        finally:
            browser.close()
            server.shutdown()


if __name__ == "__main__":
    main()
