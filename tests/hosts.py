"""Build fresh copies of each fixture and require every host to execute them."""

import asyncio
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zlib

ROOT = Path(__file__).resolve().parents[1]


def signed_crc(data):
    bits = zlib.crc32(data)
    return bits if bits < 2**31 else bits - 2**32


CHECKSUM = "examples/checksum.kf"
ASCII = signed_crc(b"123456789")
assert ASCII == -873187034
CRC_CALLS = [("ascii", [], ASCII), ("empty", [], signed_crc(b"")),
             ("accent", [], signed_crc(bytes.fromhex("c3 a9"))),
             ("reuse", [], len(b"123456789"))]

INVENTORY = json.loads((ROOT / "tests/inventory.json").read_text(encoding="utf-8"))
BROWSERS = ("wasm", "wasm-direct")


def library_files(source):
    return [ROOT / name for name in INVENTORY["libraries"].get(str(source), [])]


def library_args(source):
    return [arg for path in library_files(source) for arg in ("--lib", path)]


# Each case gives a source, command result and browser calls with independent answers.
CASES = [
    ("tests/fixtures/vocabulary.kf", 25000, [
        ("plus-pair", [2147483647], -2147483647), ("minus-pair", [-2147483648], 2147483646),
        ("scaled", [50000, 50000, 100000], 25000), ("scaled", [-5, 3, 2], -7),
        ("same", [4, 4], -1), ("same", [4, 3], 0),
        ("different", [4, 4], 0), ("different", [4, 3], -1),
        ("set", [0], 0), ("set", [-2], -1), ("above", [0, -1], -1), ("above", [0, 0], 0),
        ("at-most", [2, 2], -1), ("at-most", [3, 2], 0),
        ("at-least", [2, 2], -1), ("at-least", [2, 3], 0),
        ("nonnegative", [0], -1), ("nonnegative", [-1], 0), ("flags", [], -2),
    ]),
    ("tests/fixtures/direct-branches.kf", 4, [
        ("nested", [-1, 2], 7), ("nested", [0, -1], 8), ("nested", [1, 0], 9),
        ("transfer", [3, 7, 0], 4), ("transfer", [3, 7, 1], -4),
        ("paired", [1], -1), ("paired", [0], 2),
        ("unchanged", [17, 0], 17), ("unchanged", [-1, 1], -1),
    ]),
    ("tests/fixtures/direct.kf", 9, [
        ("bump", [2147483647], -2147483648), ("bump", [-2], -1),
        ("quotient", [-2147483648, -1], -2147483648), ("quotient", [-17, 5], -3),
        ("remainder", [-17, 5], -2),
        ("triple", [7], 21), ("right", [-1, 31], 1),
        ("flag", [-7], -1), ("flag", [0], 0), ("half", [-3], -2),
        ("clamp", [-100], -3), ("clamp", [9], 7), ("clamp", [2], 2),
        ("copies", [7, 3], 25), ("rotate", [1, 2, 3], 0), ("skip", [7], 7),
        ("span", [-1, -2, 2], -1), ("span", [2, -2, 2], 0),
        ("order", [-1, 2], -1), ("bottom", [-2147483648], -2147483648),
        ("bottom", [-5], 5), ("mirror", [5], -9),
    ]),
    ("examples/position.kf", 171, [
        ("locate", [3, 7], 171), ("locate", [7, 3], 79),
        ("xpos", [171], 3), ("ypos", [171], 7), ("advance", [287], 0),
    ]),
    ("tests/fixtures/direct-tasks.kf", 500, [
        ("total", [], 500), ("difference", [], -300), ("first", [], -300),
        ("private-depth", [8], 18), ("selected", [0], 11), ("selected", [1], 100),
        ("replies", [0], 3273), ("replies", [1], 7332), ("replies", [2], 3273),
        ("branch-job", [0], 44), ("branch-job", [1], 12),
    ]),
    ("tests/fixtures/direct-channels.kf", 221714, [
        ("refill", [], 2), ("both", [], 37), ("delivered", [], 1), ("immediate", [], 9),
        ("endpoints", [0], 12), ("endpoints", [1], 21), ("endpoints", [2], 12),
        ("parcels", [0], 221714), ("parcels", [1], 221714), ("recycle", [50], 0),
    ]),
    ("examples/tasks.kf", 500, [
        ("total", [], 500), ("difference", [], -300), ("ordered", [], -300),
        ("sizes", [], 34), ("total", [], 500),
    ]),
    ("examples/sequence-sum.kf", 8, [
        ("total", [], 8), ("empty", [], 0), ("order", [], 368),
    ]),
    ("examples/word-frequency.kf", 2, [
        ("coffee", [], 2), ("tea", [], 1), ("first-count", [], 2),
    ]),
    ("examples/map-demo.kf", 7, [
        ("score", [], 7), ("count", [], 2), ("first-score", [], 7),
        ("has-zero", [], -1), ("missing", [], 0),
    ]),
    ("examples/sequence-demo.kf", 7, [
        ("last", [], 7), ("remaining", [], 1), ("label-size", [], 6),
    ]),
    ("tests/fixtures/byte-span.kf", 2, [
        ("from", [0], 2), ("from", [2], 2), ("from", [3], 4), ("from", [4], 4),
    ]),
    ("examples/decimal-result.kf", 2, [("zero-status", [], 0), ("typo-status", [], 1), ("overflow-status", [], 2)]),
    ("examples/ranges.kf", 2, [
        ("prefix-size", [0], 0), ("prefix-size", [2], 2), ("prefix-size", [3], 3),
        ("encoded-octet", [0], 195), ("encoded-octet", [1], 169), ("text-octet", [1], 169), ("octet", [0], 195), ("octet", [1], 169), ("octet", [2], 33),
    ]),
    ("examples/clamp.kf", 10, [
        ("clamp", [-2, 0, 10], 0), ("clamp", [0, 0, 10], 0), ("clamp", [5, 0, 10], 5),
        ("clamp", [10, 0, 10], 10), ("clamp", [11, 0, 10], 10), ("clamp", [5, 10, 0], 5),
        ("clamp", [100, -3, -3], -3), ("clamp", [-2147483648, 2147483647, -2147483648], -2147483648),
        ("clamp", [2147483647, -2147483648, -1], -1),
        ("inside", [10, 0, 10], -1), ("inside", [11, 10, 0], 0), ("inside", [-3, -3, -3], -1),
    ]),
    ("examples/library/combined.kf", 20, [("combined", [4], 20), ("combined", [-3], -15)]),
    ("examples/library/difference.kf", 4, [("difference", [4], 4), ("difference", [-3], -3)]),
    ("examples/modules.kf", 20, [("twice", [4], 8), ("thrice", [4], 12), ("twice", [-3], -6)]),
    ("tests/fixtures/direct-records.kf", 73, [
        ("route", [1], 73), ("route", [0], 37), ("nested", [], 1234),
        ("cycle-pairs", [0], 1234), ("cycle-pairs", [1], 3412), ("cycle-pairs", [2], 1234),
        ("tags", [4], 11), ("stack-pairs", [], 1212), ("level-pairs", [], 2),
        ("branch-pairs", [0], 34), ("branch-pairs", [-1], 12),
    ]),
    ("tests/fixtures/direct-fields.kf", 10, [
        ("project", [], 10), ("unpack", [], 54), ("discard-fields", [100], 0),
        ("project", [], 10),
    ]),
    ("examples/generics.kf", 42, [("measure", [x], x + 5) for x in (37, -5, 0, 6)]),
    ("examples/records.kf", 37, [
        ("pack", [x, y], 10 * x + y) for x, y in [(3, 7), (7, 3), (-2, 8)]
    ] + [("score", [3, 7], 40), ("score", [0, 0], 3)]),
    ("examples/metaprogramming.kf", 42, [
        ("calculate", [x], (x + 20) * 2) for x in (1, -20, 4, -23)
    ]),
    ("tests/fixtures/computed.kf", 43, [("computed", [], 43)]),
    ("tests/fixtures/affine.kf", -32, [
        ("transform", [x], -3 * (2 * x + 3) + 1) for x in (4, -2, 0)
    ]),
    ("tests/fixtures/quotation.kf", 42, [
        ("result", [], 42), ("branch", [-3], 6), ("branch", [3], 12),
    ]),
    ("tests/fixtures/recipe.kf", 42, [("recipe", [x], x * x + 6) for x in (6, -2, 0)]),
    (CHECKSUM, ASCII, CRC_CALLS),
    ("tests/fixtures/direct-bindings.kf", 255178, [
        ("composed", [], signed_crc("é🙂!".encode())), ("caption", [], signed_crc(b"abc")),
        ("dimensions", [], 512), ("independent", [], 255178),
        ("pixel", [127, 127], 77), ("pixel", [128, 127], 149),
        ("pixel", [127, 128], 29), ("pixel", [255, 255], 255),
        ("mixed", [], signed_crc("é".encode()) + 262),
    ]),
    ("tests/fixtures/direct-link.kf", 11, [
        ("select-pair", [3, 7, 1], 3), ("select-pair", [3, 7, 0], 7),
        ("select-pair", [-5, 6, -1], -5), ("both", [3, 7], 4), ("both", [7, 3], -4),
    ]),
    ("tests/fixtures/direct-tokens.kf", 17, [
        ("choose", [8, 1], 7), ("choose", [8, 0], 9), ("nested", [10], 12),
        ("twice", [40], 42), ("mixed", [3], 4), ("no-args", [], 0),
        ("cycle", [0], 9), ("cycle", [1], 11), ("cycle", [2], 9),
    ]),
    ("examples/dispatch.kf", 43, [
        ("dispatch", [1], 43), ("dispatch", [0], 3), ("dispatch", [-1], 43),
    ]),
    ("tests/fixtures/generated.kf", 17, [("both", [5], 17)]),
    ("tests/fixtures/staged.kf", 43, [("answer", [1], 43), ("answer", [-42], 0)]),
    ("tests/fixtures/tokens.kf", 82, [
        ("choose", [41, 1], 42), ("choose", [41, 0], 40), ("nested", [10], 12),
        ("no-args", [], 0), ("owner", [], 4),
    ]),
    ("examples/storage.kf", 10, [
        ("checksum", [], 10), ("first", [], 1), ("last", [], 4), ("checksum", [], 10),
    ]),
    ("tests/fixtures/buffer.kf", 42, [
        ("at", [3], 42), ("at", [2], 0), ("write", [255], 255), ("count", [0], 0),
        ("count", [1048576], 1048576), ("independent", [], 0),
    ]),
    ("tests/fixtures/cells.kf", 10, [
        ("restart", [], 10), ("current", [], 10), ("fixed", [], 7), ("add-bonus", [], 17),
    ]),
    ("examples/math.kf", 49, [("square", [12], 144), ("calculate", [3, 4], 49)]),
    ("examples/zed/loan.kf", 9, [("loan", [], 9)]),
    ("tests/fixtures/owned.kf", 7, [("ownership", [], 7)]),
    ("examples/image.kf", 178, [("image_probe", [], 178)]),
    ("examples/stack.kf", 13726, [
        ("Copy-Pairs", [], 3412), ("Turn", [], 1423), ("Pair!", [], 6767),
        ("Weave", [], 2121), ("Caller-Depth", [5], 2), ("Stack-Probe", [], 13726)
    ]),
    ("examples/numbers.kf", 205255, [
        ("timer", [125], 205255), ("timer", [70], 110000),
        ("brightness", [9], 255), ("brightness", [10], 0), ("brightness", [-1], 0),
        ("signed-pair", [-17, 5], 1), ("signed-pair", [17, -5], 5),
        ("scale", [50000, 50000, 1001], -2497004),
        ("masked", [2, 3], 42), ("masked", [3, 2], 0),
        ("bits", [0], 2147483642), ("unsigned?", [-1, 2], 0), ("limits", [], 2147483647),
    ]),
    # MAIN already has an accumulator below nested-depth, so that call returns 52.
    ("tests/fixtures/branch.kf", 937, [
        ("select-flag", [0], 22), ("select-flag", [1], 11),
        ("select-flag", [-1], 11), ("select-flag", [2], 11),
        ("paired", [0], 2), ("paired", [1], -1),
        ("nested-depth", [1], 51), ("nested-depth", [0], 57),
        ("read-branch", [1], 178), ("read-branch", [0], 0),
        ("swap-images", [1], 255), ("swap-images", [0], 77),
        ("conditional-text", [1], 4), ("conditional-text", [0], 3),
        ("borrowed", [1], 0), ("borrowed", [0], 255),
    ]),
    ("examples/guard.kf", 5, [
        ("share", [0], 0), ("share", [4], 25), ("share", [-5], -20), ("share", [3], 33),
    ]),
    ("tests/fixtures/loops.kf", 536, [
        ("countdown", [0], 0), ("countdown", [1], 0), ("countdown", [256], 0),
        ("at-least-once", [0], -1), ("at-least-once", [3], 0),
        ("nested", [0], 0), ("nested", [3], 6), ("loop-depth", [], 1),
        ("alternate", [0], 77), ("alternate", [1], 255), ("alternate", [2], 77),
        ("filter", [1], 0), ("filter", [2], 178), ("grow", [3], 3),
        ("exit-values", [], 14), ("guarded-loop", [3, 0], 3), ("guarded-loop", [3, 1], 0),
    ]),
    ("tests/fixtures/direct-loops.kf", 6, [
        ("flip-n", [3, 7, 0], 4), ("flip-n", [3, 7, 1], 4), ("flip-n", [3, 7, 2], -4),
        ("cross", [3, 7, 0], -4), ("cross", [3, 7, 1], 4), ("cross", [3, 7, 2], -4),
        ("nested", [0], 0), ("nested", [3], 6), ("guarded", [3, 0], 3),
        ("guarded", [3, 1], 0), ("exit-values", [], 14), ("once", [4], 5),
    ]),
    # total leaves outside's 3 below probe-loop, so each nested depth query reads 3.
    ("tests/fixtures/direct-depth.kf", 12, [
        ("level", [], 0), ("measure-depth", [9], 1), ("outside", [5], 3),
        ("probe-loop", [0], 0), ("probe-loop", [3], 6), ("total", [], 12), ("measure-depth", [-1], 1),
    ]),
    ("examples/loops.kf", 10, [
        ("sum-to", [0], 0), ("sum-to", [1], 1), ("sum-to", [4], 10),
        ("sum-to", [-1], 0), ("sum-to", [-3], 0), ("sum-to", [100], 5050),
    ]),
    ("tests/fixtures/direct-strings.kf", 26, [
        ("utf8-nip", [], 2), ("independent", [], 26), ("choice", [1], 6), ("choice", [0], 8),
        ("repeat-text", [0], 0), ("repeat-text", [1000], 2000),
        ("loans", [], 3), ("mixed", [], 42), ("recycle", [100], 0), ("independent", [], 26),
    ]),
    ("examples/text.kf", 4, [("message_size", [], 4)]),
    ("tests/fixtures/borrowed.kf", 10, [
        ("utf8", [], 2), ("reuse", [], 2), ("twice", [], 6), ("wrapped", [], -2147483648)
    ]),
]


def run(args, cwd, stage, timeout=30, env=None):
    try:
        result = subprocess.run(args, cwd=cwd, capture_output=True, timeout=timeout, env=env)
    except (OSError, subprocess.TimeoutExpired) as error:
        raise RuntimeError(f"{stage}: {error}") from error
    if result.returncode:
        detail = result.stderr.decode(errors="replace").strip()
        if result.returncode < 0 or "wasm trap" in detail:
            stage = "trap"
        raise RuntimeError(f"{stage}: exit {result.returncode} {detail}")
    return result.stdout


def build_compiler():
    if compiler := os.environ.get("KFORTH_BIN"):
        return Path(compiler).resolve()
    messages = run(
        ["cargo", "build", "--release", "--locked", "--message-format=json-render-diagnostics"],
        ROOT, "compiler build", timeout=180,
    )
    for line in messages.splitlines():
        msg = json.loads(line)
        if msg["reason"] == "compiler-artifact" and msg["target"]["name"] == "kforth" and msg["executable"]:
            return Path(msg["executable"])
    raise RuntimeError("compiler build: Cargo returned no kforth binary")


def command(path, host, work, answer):
    args = [path]
    if host == "wasi":
        runner = os.environ.get("WASMTIME", "wasmtime")
        print(run([runner, "--version"], work, "startup").decode().strip())
        args = [runner, "run", path]
    if isinstance(answer, tuple):
        text, result = answer
        out = subprocess.run(args, cwd=work, capture_output=True, timeout=10)
        if (out.returncode, out.stdout, out.stderr) != (0, text.encode(), f"result: {result}\n".encode()):
            raise RuntimeError(f"incorrect output or result: {out}")
        return f"stdout = {out.stdout!r}, result = {result}"
    if isinstance(answer, str):
        try:
            result = subprocess.run(args, cwd=work, capture_output=True, timeout=30)
        except (OSError, subprocess.TimeoutExpired) as error:
            raise RuntimeError(f"execution: {error}") from error
        if not result.returncode or result.stdout or answer.encode() not in result.stderr:
            raise RuntimeError(f"expected {answer!r}, got {result}")
        if host == "wasi" and b"wasm trap" not in result.stderr:
            raise RuntimeError(f"expected Wasm trap, got {result.stderr!r}")
        return f"rejected with {answer!r}"
    output = run(args, work, "execution")
    expected = f"{answer}\n".encode()
    if output != expected:
        raise RuntimeError(f"wrong answer: expected {expected!r}, got {output!r}")
    return f"stdout = {output!r}"


async def browser(path, calls, direct_source):
    from playwright.async_api import async_playwright

    async with async_playwright() as playwright:
        chromium = await playwright.chromium.launch(
            headless=True, executable_path=os.environ.get("CHROMIUM")
        )
        try:
            print("Chromium", chromium.version)
            page = await chromium.new_page()
            controls = await page.evaluate(
                """async ([bytes, calls, directSource]) => {
                    const module = await WebAssembly.compile(new Uint8Array(bytes));
                    if (WebAssembly.Module.imports(module).length)
                        throw new Error("unexpected browser imports");
                    const fresh = async () => (await WebAssembly.instantiate(module, {})).exports;
                    const exports = await fresh();
                    const withOutput = calls[0].length === 4;
                    const expected = new Set(calls.map(c => c[0]));
                    if (withOutput) {
                        expected.add("__kf_output_ptr");
                        expected.add("__kf_output_len");
                    }
                    for (const {name, kind} of WebAssembly.Module.exports(module)) {
                        if (kind === "memory" && name === "memory") continue;
                        if (kind !== "function" || !expected.delete(name))
                            throw Error("unexpected or untested export " + name);
                    }
                    if (expected.size) throw Error("missing exports " + [...expected]);
                    if (withOutput && (exports.__kf_output_ptr.length || exports.__kf_output_len.length))
                        throw Error("output getters must take no arguments");
                    function read(e) {
                        const length = e.__kf_output_len(), ptr = e.__kf_output_ptr();
                        if (length === 0 && ptr !== 0) throw Error("stale output pointer");
                        if (length < 0 || length > 8192 || (length && ptr <= 0))
                            throw Error("invalid output range");
                        const view = new Uint8Array(e.memory.buffer, ptr, length);
                        return new TextDecoder("utf-8", {fatal:true, ignoreBOM:true}).decode(view);
                    }
                    const other = await fresh();
                    if (withOutput && (read(exports) || read(other))) throw Error("initial text");
                    if (directSource === "examples/image.kf") {
                        // White-box check of the scratch frame. Red alone cannot expose lost alpha.
                        exports.image_probe();
                        const frame = new Uint8Array(exports.memory.buffer);
                        const start = frame.indexOf(178);
                        if (start < 0) throw Error("missing filtered image");
                        for (let i = 0; i < 256 * 256; i++) {
                            const quadrant = (i % 256 >= 128 ? 1 : 0) + (i >= 32768 ? 2 : 0);
                            const v = [178, 106, 226, 0][quadrant], p = start + 4 * i;
                            if (frame[p] !== v || frame[p+1] !== v || frame[p+2] !== v || frame[p+3] !== 255)
                                throw Error("wrong filtered RGBA at pixel " + i);
                        }
                    }
                    if (directSource === "tests/fixtures/binding-work.kf") {
                        let size;
                        for (let i = 0; i < 3; i++) {
                            try { exports.copies(64); throw Error("missing image work trap"); }
                            catch (e) { if (!(e instanceof WebAssembly.RuntimeError)) throw e; }
                            if (read(exports) || exports.current() !== 0 || exports.copies(0) !== 255)
                                throw Error("image trap leaked state");
                            if (i && exports.memory.buffer.byteLength !== size)
                                throw Error("image arena grew after warmup");
                            size = exports.memory.buffer.byteLength;
                        }
                    }
                    if (directSource === "tests/fixtures/direct-channels.kf") {
                        const size = exports.memory.buffer.byteLength;
                        if (exports.recycle(4000) || exports.memory.buffer.byteLength !== size)
                            throw Error("closed channels leaked slots or nested strings");
                    }
                    if (directSource === "tests/fixtures/map-work.kf") {
                        const size = exports.memory.buffer.byteLength;
                        if (exports.churn(21843) !== 1 || exports.memory.buffer.byteLength !== size)
                            throw Error("map replacement leaked empty key or value handles");
                    }
                    if (directSource === "tests/fixtures/direct-fields.kf") {
                        const size = exports.memory.buffer.byteLength;
                        if (exports["discard-fields"](100000) || exports.memory.buffer.byteLength !== size)
                            throw Error("discarded record fields leaked string descriptors");
                    }
                    if (directSource === "tests/fixtures/direct-strings.kf") {
                        // A free list left over from another arena can overlap a growing string.
                        if (exports.recycle(1) || exports["repeat-text"](20) !== 40 ||
                            exports.independent() !== 26) throw Error("stale string handle");
                        // Length alone cannot expose a missing prefix copy on relocation.
                        const pages = exports.memory.buffer.byteLength;
                        exports.independent();
                        if (!new TextDecoder().decode(exports.memory.buffer).includes("é🙂"))
                            throw Error("wrong bytes after string growth");
                        exports.recycle(100000);
                        if (exports.memory.buffer.byteLength !== pages)
                            throw Error("empty owners leaked descriptors");
                    }
                    if (directSource === "tests/fixtures/text-work.kf") {
                        let size;
                        for (let i = 0; i < 4; i++) {
                            try { exports.grow(65537); throw Error("missing text trap"); }
                            catch (e) { if (!(e instanceof WebAssembly.RuntimeError)) throw e; }
                            if (read(exports) || exports.current() !== 0 || exports.grow(1) !== 32)
                                throw Error("text trap leaked state");
                            if (i && exports.memory.buffer.byteLength !== size)
                                throw Error("text calls grew memory after warmup");
                            size = exports.memory.buffer.byteLength;
                            exports.grow(0);
                        }
                    }
                    if (exports["read-large"]) {
                        let afterWarmup;
                        for (let i = 0; i < 64; i++) {
                            for (const [fn, arg] of [[exports["read-large"], 1048576], [exports.update, 4]]) {
                                try { fn(arg); throw Error("missing bounds trap"); }
                                catch (e) { if (!(e instanceof WebAssembly.RuntimeError)) throw e; }
                            }
                            if (exports.observe() !== 300 || exports["read-large"](0) !== 0)
                                throw Error("failed access changed state");
                            if (i === 3) afterWarmup = exports.memory.buffer.byteLength;
                        }
                        if (exports.memory.buffer.byteLength !== afterWarmup)
                            throw Error("linear memory grew on repeated bounds failures");
                    }
                    function compare(exports, call, index, fault) {
                        const [name, args, answer, output] = call;
                        if (exports[name].length !== args.length)
                            throw Error("wrong export arity");
                        const previous = withOutput && exports.__kf_output_ptr();
                        let value;
                        try { value = exports[name](...args) ?? null; }
                        catch (e) {
                            if (!(e instanceof WebAssembly.RuntimeError)) throw e;
                            value = "trap";
                        }
                        if (fault === "result") value ^= 1;
                        if (value !== answer) throw Error("result expected " + answer + ", got " + value);
                        if (exports.observe && other.observe() !== 300) throw Error("shared storage");
                        if (exports.checksum && exports.first && (other.first() || other.last()))
                            throw Error("shared checksum bytes");
                        if (!withOutput) return;
                        const text = read(fault === "getter" ?
                            {...exports, __kf_output_ptr: () => previous} : exports);
                        if (text !== output) {
                            const encoder = new TextEncoder();
                            const a = encoder.encode(output), b = encoder.encode(text);
                            let n = 0;
                            while (n < a.length && a[n] === b[n]) n++;
                            throw Error("output byte " + n + " expected " + a[n] + ", got " + b[n]);
                        }
                        if (!index) exports.memory.grow(1);
                        if (read(other) || read(exports) !== text) throw Error("output lifetime");
                    }
                    const caught = [];
                    if (directSource === "tests/fixtures/output-trap.kf") {
                        for (const [fault, i, message] of [
                            ["result", 0, "result expected 4, got 5"],
                            ["getter", 1, "stale output pointer"],
                        ]) {
                            const trial = await fresh();
                            if (i) compare(trial, calls[0], 0);
                            try { compare(trial, calls[i], i, fault); }
                            catch (e) {
                                if (e.message !== message) throw e;
                                caught.push(message);
                                continue;
                            }
                            throw Error("missed control " + fault);
                        }
                    }
                    // Keep layout probes and deliberate faults out of both clean traces.
                    for (let pass = 1; pass <= 2; pass++) {
                        const instance = await fresh();
                        if (withOutput && read(instance)) throw Error("initial text");
                        for (const [i, call] of calls.entries()) {
                            try { compare(instance, call, i); }
                            catch (e) {
                                const [name, args] = call;
                                throw Error("instance " + pass + " call " + (i+1) + " " +
                                            name + "(" + args + "): " + e.message);
                            }
                        }
                    }
                    return caught;
                }""",
                [list(path.read_bytes()), calls, direct_source],
            )
            for message in controls:
                print(f"PASS comparison control caught {message}")
            return f"{len(calls)} calls on each of two instances, no imports"
        finally:
            await chromium.close()


def build_env(host, work):
    if host == "wasm-direct":
        # No Cargo override, binary search path, cached crates or Rust toolchain.
        return {"PATH": "", "CARGO_NET_OFFLINE": "true", "CARGO_HOME": str(work / "empty")}
    return None


def check_host(compiler, host, work, source, answer, calls, *, caller=None, project=None):
    if host in BROWSERS:
        work = Path(tempfile.mkdtemp(dir=work))
    inputs = ["--project", project] if project else [caller or ROOT / source]
    extras = [] if project else library_args(source)
    raw = run([compiler, "build", *inputs, "--target", host, *extras], work, "build",
              timeout=120, env=build_env(host, work))
    path = Path(raw.decode().rstrip("\r\n"))
    if not path.is_file() or not path.resolve().is_relative_to(work / "target" / "kforth"):
        raise RuntimeError(f"build: unexpected artifact path {path}")
    if host not in BROWSERS:
        return command(path, host, work, answer)
    parts = path.resolve().relative_to(work / "target" / "kforth").parts
    expected = ("program.wasm",) if host == "wasm-direct" else (
        "target", "wasm32-unknown-unknown", "release", "program.wasm")
    if host == "wasm-direct" and os.environ.get("KF_TEST_OPT") == "1":
        expected = ("opt-1", *expected)
    if parts[1:] != (host, *expected) or not path.read_bytes().startswith(b"\0asm"):
        raise RuntimeError(f"wrong {host} artifact {path}")
    if host == "wasm-direct" and any(work.rglob("Cargo.toml")):
        raise RuntimeError("direct build created a Cargo package")
    calls = browser_calls(source, host, calls)
    try:
        direct_source = str(source) if host == "wasm-direct" else None
        return asyncio.run(asyncio.wait_for(browser(path, calls, direct_source), timeout=45))
    except Exception as error:
        raise RuntimeError(f"browser: {error!r}") from error


def browser_calls(source, host, calls):
    # The REPL stack list omits void exports and deliberate traps.
    if source == "tests/fixtures/direct-depth.kf":
        calls = calls + [("forward", [], None)]
    if source == "tests/fixtures/direct.kf":
        calls = calls + [("quotient", [7, 0], "trap"), ("right", [-1, 32], "trap")]
    if source == "examples/ranges.kf":
        calls = calls + [("prefix-size", [n], "trap") for n in [-1, 1, 4, 2147483647]]
        calls += [("octet", [3], "trap"), ("prefix-size", [2], 2)]
    if source == "tests/fixtures/buffer.kf":
        calls = calls + [(fn, [n], "trap") for fn, n in [
            ("at", -1), ("at", 4), ("write", -1), ("write", 256),
            ("count", -1), ("count", 1048577), ("count", 2147483647),
        ]] + [("at", [2], 0)]
    if source == "tests/fixtures/binding-work.kf":
        direct = host == "wasm-direct"
        calls = list(calls)
        for name, limit, result, over in [
            ("filters", 63, 0, 255), ("copies", 63, 255, 255), ("reads", 131070, 32, 32),
        ]:
            calls += [
                (name, [limit], result, "A"),
                (name, [limit+1], "trap" if direct else over, "" if direct else "A"),
                ("current", [], limit if direct else limit+1, ""),
                ("read-pixel", [0, 0], 0, "A"),
            ]
    if source == "tests/fixtures/text-work.kf":
        # Ordinary Rust exports have no text meter. Direct uses the interpreter's 4 MiB.
        direct = host == "wasm-direct"
        calls = calls + [
            ("grow", [65537], "trap" if direct else 2097184, "" if direct else "A"),
            ("current", [], 65536 if direct else 65537, ""),
            ("copy-size", [43691], "trap" if direct else 1398112, ""),
            ("grow", [1], 32, "A"), ("current", [], 1, ""),
        ]
    # Even a single-call example must survive a second invocation on the same instance.
    return calls * 2 if len(calls) == 1 else calls


def check_projects(compiler, work):
    library = work / "shared library"
    shutil.copytree(ROOT / "examples/library", library)
    for name, answer in [("combined", 20), ("difference", 4)]:
        project = library / name
        for args in [["init", project, f"../{name}.kf"],
                     ["add", project, "../double.kfp", "../triple.kfp"],
                     ["add", project, "--dependency", "../base.kfp"],
                     ["lock", project]]:
            run([compiler, "project", *args], work, "project")
        if (project / "kforth.lock").read_bytes() != (library / "kforth.lock").read_bytes():
            raise RuntimeError(f"unexpected pins for {name}")
        for host in ("native", "wasi", *BROWSERS):
            result = check_host(compiler, host, work, f"examples/library/{name}.kf",
                                answer, [(name, [4], answer)], project=project)
            print(f"PASS locked {host} {name} = {answer}, {result}")


def check_checksum(compiler, work):
    bad = ROOT / "tests/fixtures/bad-crc.kf"
    rejected = subprocess.run([compiler, "check", bad], cwd=work, capture_output=True, timeout=10)
    assert rejected.returncode == 1 and not rejected.stdout and b"&String" in rejected.stderr
    print("PASS checker rejects checksum without a shared loan")

    # Change exactly one bit for one comparison. Infrastructure failures must propagate.
    try:
        check_host(compiler, "native", work, CHECKSUM, ASCII ^ 1, [])
    except RuntimeError as error:
        wrong = f"{ASCII ^ 1}\n".encode()
        actual = f"{ASCII}\n".encode()
        if str(error) != f"wrong answer: expected {wrong!r}, got {actual!r}":
            raise
        print(f"PASS native {CHECKSUM} one-bit control caught {error}")
    else:
        raise RuntimeError(f"native {CHECKSUM} accepted the wrong checksum")

    empty = dict(os.environ, CARGO_HOME=str(work / "empty-home"))
    result = subprocess.run([compiler, "build", ROOT / CHECKSUM], env=empty, cwd=work,
                            capture_output=True, timeout=30)
    assert result.returncode == 1 and not result.stdout, result
    assert b"cargo fetch --locked" in result.stderr and b"crc" in result.stderr, result.stderr
    math = subprocess.run([compiler, "build", ROOT / "examples/math.kf"], env=empty,
                          cwd=work, capture_output=True, check=True, timeout=90)
    command(Path(math.stdout.decode().strip()), "native", work, 49)
    print("PASS missing crate blocks prior result while arithmetic builds with an empty cache")

    # Each command has one entry point. Reuse the exports verbatim, selecting a new main.
    source = (ROOT / CHECKSUM).read_text(encoding="utf-8")
    for name, _, answer in CRC_CALLS[1:]:
        probe = work / f"checksum-{name}.kf"
        probe.write_text(source.replace(") ascii ;", f") {name} ;"), encoding="utf-8")
        for host in ["native", "wasi"]:
            try:
                result = check_host(compiler, host, work, probe, answer, [])
            except RuntimeError as error:
                raise RuntimeError(f"{host} {probe.name}: {error}") from error
            print(f"PASS {host} {probe.name}: {result}")


def check_task_order(compiler, work):
    program = (ROOT / "examples/tasks.kf").read_text()
    for word, expected in [("difference", -300), ("ordered", -300), ("sizes", 34)]:
        probe = work / f"{word}.kf"
        probe.write_text(program.replace("( -- i32 ) total ;", f"( -- i32 ) {word} ;"))
        for host in ["native", "wasi"]:
            result = check_host(compiler, host, work, probe, expected, [])
            print(f"PASS {host} {word}: {result}")
    reversed_values = work / "reversed.kf"
    reversed_values.write_text(program.replace("join swap join swap -", "join swap join -")
                               .replace("( -- i32 ) total ;", "( -- i32 ) difference ;"))
    try:
        check_host(compiler, "native", work, reversed_values, -300, [])
    except RuntimeError as err:
        if "wrong answer" not in str(err) or "got b'300" not in str(err):
            raise
    else:
        raise AssertionError("reversed handle control escaped detection")
    print("PASS reversed subtraction rejected with observed +300")


def portable_cases():
    output = [
        ("tests/fixtures/algorithm-work.kf", 0, [
            ("traverse", [7], 10, "3 7 "), ("current", [], 7, ""),
            ("traverse", [0], "trap", ""), ("current", [], 7, ""),
            ("divide", [0], "trap", ""), ("divide", [4], 5, ""),
            ("seeded", [], 42, ""), ("no-visits", [], 0, ""),
            ("traverse", [-2], 1, "3 -2 "), ("current", [], -2, ""),
        ]),
        ("tests/fixtures/binding-work.kf", ("A", 0), [
            ("read-pixel", [128, 127], 255, "A"),
            ("read-pixel", [-1, 0], "trap", ""), ("read-pixel", [256, 0], "trap", ""),
            ("read-pixel", [0, -1], "trap", ""), ("read-pixel", [0, 256], "trap", ""),
            ("current", [], 127, ""), ("read-pixel", [0, 0], 0, "A"),
        ]),
        ("tests/fixtures/text-work.kf", ("A", 64), [
            ("grow", [65536], 2097152, "A"), ("current", [], 65536, ""),
            ("copy-size", [43690], 1398080, ""),
        ]),
        ("tests/fixtures/storage-work.kf", ("1 ", 101), [
            ("status", [], 0, ""), ("budget", [0], 101, "1 "),
            ("budget", [1], "trap", ""), ("status", [], 101, ""),
            ("overflow", [], "trap", ""), ("status", [], 101, ""),
            ("interrupted", [], "trap", ""), ("status", [], 101, ""),
            ("fit", [], 201, "2 "), ("clear-spare", [], None, ""),
            ("clear-spare", [], "trap", ""), ("budget", [0], 303, "3 "),
        ]),
        ("examples/format.kf", ("A   B\nAB\n7 \n", 7), [
            ("report", [], 7, "A   B\nAB\n7 \n"),
            ("gap", [-3], None, "AB\n"), ("gap", [0], None, "AB\n"),
            ("gap", [1], None, "A B\n"), ("gap", [3], None, "A   B\n"),
            ("gap", [8189], None, "A" + " " * 8189 + "B\n"),
            ("gap", [8190], "trap", ""), ("gap", [2], None, "A  B\n"),
        ]),
        ("tests/fixtures/output.kf", ("A\n", 7), [
            ("letter", [], 7, "A\n"), ("quiet", [], 9, ""),
            ("number", [-2147483648], None, "-2147483648 \n"),
            ("risky", [0], "trap", ""), ("quiet", [], 9, ""), ("risky", [2], 4, "X"),
            ("scalar", [0], 0, "\0"), ("scalar", [55296], "trap", ""),
            ("scalar", [65279], 65279, "\ufeff"), ("scalar", [128578], 128578, "🙂"),
            ("repeat-emoji", [2048], 0, "🙂" * 2048), ("repeat-emoji", [2049], "trap", ""),
            ("suffix", [128578, 8188], None, " " * 8188 + "🙂"),
            ("suffix", [128578, 8189], "trap", ""), ("quiet", [], 9, ""),
            ("padded", [-2147483648, 8180], None, " " * 8180 + "-2147483648 "),
            ("padded", [-2147483648, 8181], "trap", ""),
            ("number", [0], None, "0 \n"), ("number", [2147483647], None, "2147483647 \n"),
            ("scalar", [233], 233, "é"), ("scalar", [8364], 8364, "€"),
            ("scalar", [1114111], 1114111, chr(1114111)),
            ("scalar", [1114112], "trap", ""), ("scalar", [-1], "trap", ""),
            ("pair", [65, 66], 65, "BA"), ("pair", [57343, 67], "trap", ""),
            ("quiet", [], 9, ""), ("letter", [], 7, "A\n"),
        ]),
        ("tests/fixtures/output-trap.kf", "division by zero", [
            ("fail", [2], 4, "A"), ("fail", [0], "trap", ""), ("fail", [4], 2, "A"),
        ]),
    ]
    failures = [
        ("tests/fixtures/channel-work.kf", 1, [
            ("good", [7], 7, "A"),
            *[call for name in ("blocked", "cancelled", "empty", "drained", "gone", "abandoned")
              for call in [(name, [], "trap", ""), ("current", [], 7, ""), ("good", [7], 7, "A")]],
            ("tickets", [1], "trap", ""), ("tickets", [0], 1, ""),
            *[call for name, limit, result in [
                ("collected", 64, 0), ("sends", 64, 0), ("direct", 32, 16384),
                ("workers", 16, 16384), ("queued", 16, 16384), ("send-bytes", 31, 16384),
            ] for call in [(name, [limit + 1], "trap", ""), (name, [limit], result, "")]],
            ("good", [9], 9, "A"), ("current", [], 9, ""),
        ]),
        ("tests/fixtures/task-work.kf", 0, [
            ("risky", [0], "trap", ""), ("current", [], 3, ""),
            ("live", [0], 0, ""), ("live", [1], "trap", ""), ("live", [0], 0, ""),
            ("starts", [65], "trap", ""), ("starts", [64], 0, ""),
            ("steps", [9999], 0, ""), ("one-more", [9999], "trap", ""),
            ("steps", [10000], "trap", ""), ("steps", [9999], 0, ""),
            ("text-work", [2047], "trap", ""), ("text-work", [2046], 2048, ""),
            ("transfers", [17], "trap", ""), ("transfers", [16], 16384, ""),
            ("result-bytes", [16], "trap", ""), ("result-bytes", [15], 2, ""),
            ("input-bytes", [16], "trap", ""), ("input-bytes", [15], 2, ""),
            ("risky", [4], 3, "A"), ("risky", [0], "trap", ""),
            ("current", [], 4, ""), ("risky", [3], 4, "A"), ("current", [], 3, ""),
        ]),
        ("tests/fixtures/task-failure.kf", "division by zero", [
            ("risky", [0], "trap"), ("current", [], 3),
            ("excess", [], "trap"), ("blocked", [], "trap"), ("closed", [], "trap"),
            ("limit", [65], "trap"), ("limit", [64], 0),
            ("risky", [3], 4), ("current", [], 7),
        ]),
        ("tests/fixtures/map-work.kf", 42, [
            ("key", [0], signed_crc("é".encode())), ("key", [1], signed_crc("e\u0301".encode())),
            ("key", [2], 0), ("key", [-1], "trap"), ("key", [3], "trap"),
            ("order", [], 5), ("unicode", [], 75), ("empty-key", [], 2),
            ("absent", [], "trap"), ("gone", [], "trap"), ("point", [], 42),
            ("capacity", [1], 1), ("capacity", [0], "trap"), ("capacity", [-1], "trap"),
            ("capacity", [1025], "trap"), ("current", [], 1), ("rescued", [], 24),
            ("shifted", [], signed_crc(b"next")), ("recycle", [1872], 0), ("recycle", [1873], "trap"),
            ("churn", [21843], 1), ("churn", [21844], "trap"),
            ("key-size", [64], 1024), ("key-size", [65], "trap"), ("edit-key", [], 7),
            ("shift-many", [], 234), ("scans", [2978], 0), ("scans", [2979], "trap"), ("rescued", [], 24),
        ]),
        ("tests/fixtures/sequence-work.kf", 42, [
            ("digest", [], signed_crc(bytes.fromhex("c3 a9 f0 9f 99 82"))),
            ("point-at", [0], 42), ("point-at", [-1], "trap"), ("point-at", [1], "trap"),
            ("test-capacity", [2], 2), ("test-capacity", [0], "trap"),
            ("test-capacity", [1025], "trap"), ("test-capacity", [-1], "trap"),
            ("current", [], 2), ("twice", [], "trap"), ("test-capacity", [1], 1),
            ("recycle", [4000], 0), ("work", [64], "trap"), ("work", [63], 0),
            ("zero", [], 0), ("current", [], 1),
            ("leaves", [3120], 0), ("leaves", [3121], "trap"), ("popped", [], 24),
        ]),
        ("tests/fixtures/range-work.kf", 230, [
            ("digits", [], 0), ("copy", [1, 0, 2], 230), ("copy", [3, 3, 0], 230),
            ("copy", [1, 0, 3], "trap"), ("digits", [], 230),
            ("copy", [0, 1, 3], "trap"), ("digits", [], 230),
            ("copy", [0, 0, -1], "trap"), ("copy", [4, 0, 0], "trap"),
            ("copy", [-1, 0, 1], "trap"), ("copy", [0, 2147483647, 2], "trap"),
            ("rollback", [1], "trap"), ("digits", [], 230),
            ("work", [1], "trap"), ("work", [0], 230),
            ("task", [3], "trap"), ("task", [4], 4),
            ("rollback", [2], 123), ("copy", [0, 1, 2], 112),
        ]),
        ("tests/fixtures/direct-storage.kf", 77, [
            ("alias", [1], -2), ("alias", [0], 10), ("value", [], -190),
            ("move", [], "trap"), ("size", [], 2), ("remove", [], 0),
            ("remove", [], "trap"), ("transfer", [], 4), ("peek", [], 77),
            ("size", [], "trap"), ("replace", [1], None), ("swap-owners", [], None),
            ("size", [], 2), ("remove", [], 1), ("reset-byte", [], 0),
            ("replace", [-1], "trap"), ("replace", [1048577], "trap"), ("size", [], 2),
            ("replace", [0], None), ("size", [], 0), ("copy-byte", [], 53),
        ]),
        ("tests/fixtures/retained.kf", 404, [
            ("observe", [], 300), ("update", [0], 404), ("update", [4], "trap"),
            ("observe", [], 404), ("exceed", [], "trap"), ("update", [1], 505),
            ("read-large", [1048576], "trap"), ("read-large", [0], 0),
        ]),
        ("tests/fixtures/branch-trap.kf", "division by zero",
         [("trap-if", [0], 42), ("trap-if", [2], "trap"), ("trap-if", [0], 42)]),
        ("tests/fixtures/image-bounds.kf", "pixel coordinates out of bounds", [("bad_pixel", [], "trap")]),
        ("tests/fixtures/divide-zero.kf", "division by zero",
         [("divide-by", [3], 4), ("divide-by", [0], "trap"), ("divide-by", [-2], -6)]),
        ("tests/fixtures/invalid-shift.kf", "shift count",
         [("shift-by", [31], -2147483648), ("shift-by", [32], "trap"), ("shift-by", [-1], "trap")]),
    ]
    return [*output, *CASES, *failures]


def require_exact(label, expected, actual):
    if expected != actual:
        raise RuntimeError(f"{label}: missing {sorted(expected - actual)}, extra {sorted(actual - expected)}")


def compare_plans(cases):
    # Only the ordinary (non-task) binding and text meters differ between targets.
    limits = {
        "tests/fixtures/binding-work.kf": {"filters", "copies", "reads", "current"},
        "tests/fixtures/text-work.kf": {"grow", "copy-size", "current"},
    }
    calls = exceptions = 0
    for source, _, base in cases:
        rust, direct = (browser_calls(source, host, base) for host in BROWSERS)
        if len(rust) != len(direct):
            raise RuntimeError(f"{source}: different browser trace lengths")
        for i, (left, right) in enumerate(zip(rust, direct), 1):
            calls += 1
            if left == right:
                continue
            if left[:2] != right[:2] or left[0] not in limits.get(source, ()):
                raise RuntimeError(f"{source} call {i}: incompatible expectations {left} vs {right}")
            print(f"LIMIT {source} call {i}: wasm {left} vs wasm-direct {right}")
            exceptions += 1
    print(f"Browser traces: {calls} calls, {calls - exceptions} shared answers, {exceptions} limit checks")


def inventory(cases):
    roots = {source for source, _, _ in cases}
    if len(roots) != len(cases) or not all(calls for _, _, calls in cases):
        raise RuntimeError("duplicate or empty portable case")
    rejected = {f"tests/fixtures/{name}.kf": reason for name, reason in INVENTORY["rejected"].items()}
    ui = INVENTORY["interactive"]
    graphs = INVENTORY["libraries"]
    libraries = {path for paths in graphs.values() for path in paths}
    classified = [*roots, *rejected, *libraries, *INVENTORY["sessions"], INVENTORY["goals"], INVENTORY["contracts"], INVENTORY["assertions"], ui]
    if len(set(classified)) != len(classified) or not graphs.keys() <= roots:
        raise RuntimeError("overlapping fixture roles or unused library graph")
    files = {p.relative_to(ROOT).as_posix() for d in ("examples", "tests/fixtures", "stdlib")
             for p in (ROOT / d).rglob("*.kf")}
    require_exact("fixture inventory", files, set(classified))
    expected = {(source, host) for source in roots | rejected.keys() | {ui} for host in ("wasm", "wasm-direct")}
    return rejected, expected


def check_rejections(compiler, work, rejected, completed):
    ui = INVENTORY["interactive"]
    for source in [*rejected, ui]:
        path = ROOT / source
        check = subprocess.run([compiler, "check", path], cwd=work, capture_output=True, timeout=10)
        if source == ui:
            if check.returncode or check.stderr:
                raise RuntimeError(f"{source} must pass checking: {check}")
        elif check.returncode != 1 or check.stdout or not check.stderr.startswith(
                f"{path}:{rejected[source]}".encode()):
            raise RuntimeError(f"wrong checker rejection for {source}: {check}")
        for host in BROWSERS:
            dest = Path(tempfile.mkdtemp(dir=work))
            result = subprocess.run([compiler, "build", path, "--target", host], cwd=dest,
                                    env=build_env(host, dest), capture_output=True, timeout=15)
            reason = check.stderr
            if source == ui:
                message = ("UI words require an interactive browser session" if host == "wasm"
                           else "wasm-direct: unsupported type Label in `tick`")
                reason = f"{path}: {message}\n".encode()
            if (result.returncode != 1 or result.stdout or result.stderr != reason
                    or (dest / "target").exists()):
                raise RuntimeError(f"{host} {source}: wrong rejection or artifact: {result}")
            completed.add((source, host))
            print(f"PASS {host} {source}: {'UI exclusion' if source == ui else 'source rejection'}")


def check_assertions(compiler, work, targets=(None, "native", "wasi", *BROWSERS)):
    original = (ROOT / INVENTORY["assertions"]).read_text(encoding="utf-8")
    source = work / "assertion checks.kf"
    # Three independent faults in one suite also check that a failed assertion
    # does not skip later probes. Reuse the path to detect stale harnesses.
    mutant = original.replace("-> 49", "-> 48").replace("-> 2 1", "-> 1 2").replace(
        "6 square -> 36", "6 square -> 1 0 /")
    for target in targets:
        args = [compiler, "test", source]
        if target:
            args.extend(["--target", target])
        for text in (original, mutant, original):
            source.write_text(text, encoding="utf-8")
            result = subprocess.run(args, cwd=work, capture_output=True, text=True, timeout=90)
            if text == original:
                assert result.returncode == 0 and result.stdout == "15 passed, 0 failed\n", result
                assert not result.stderr, result
            else:
                assert result.returncode != 0 and not result.stdout, result
                for term in ["assertion checks.kf:8:5:", "test `squares`",
                             "expected [48], actual [49]", "expected [1, 2], actual [2, 1]",
                             "expected expression trapped", "12 passed, 3 failed"]:
                    assert term in result.stderr, (term, result)
        for bad in ["test: rejected T{ drop -> trap }T ;", ": broken ( -- ) drop ;"]:
            source.write_text(original + bad, encoding="utf-8")
            result = subprocess.run(args, cwd=work, capture_output=True, text=True, timeout=10)
            assert result.returncode != 0 and "underflow" in result.stderr, result
            assert not result.stdout and "passed" not in result.stderr, result
        print(f"PASS assertions {target or 'interpreter'}: 15 cases, 3 mutations, recovery, 2 rejections")


def check_goals(compiler, work, targets=(None, "native", "wasi", *BROWSERS)):
    import hashlib
    source = (ROOT / INVENTORY["goals"]).read_text()
    body = ">r max r> min"
    answer = [min(10, max(0, n)) for n in (5, -3, 99)]

    def oracle(row):
        assert row["goal"] == "limit" and row["body"] == body
        assert row["passed"] == [2, 1, 1]
        assert row["hash"] == hashlib.sha256(body.encode()).hexdigest()

    try:
        oracle({"goal": "limit", "body": "drop drop", "passed": [2, 1, 1]})
    except AssertionError:
        print("PASS goal oracle rejected a fabricated answer")
    else:
        raise AssertionError("insensitive goal oracle")

    def local(directory, *args, failure=None):
        # No tools on PATH, disposable home and no remote provider settings.
        env = dict(PATH="", HOME=str(directory), CARGO_NET_OFFLINE="true")
        proc = subprocess.run([compiler, *args], cwd=directory, capture_output=True,
                              env=env, text=True, timeout=40)
        if failure is not None:
            assert proc.returncode and failure in proc.stderr, (args, proc.stderr[:250])
        else:
            assert proc.returncode == 0 and not proc.stderr, (args, proc.stderr[:250])
        return proc.stdout

    first = None
    for trial in (1, 2):
        directory = work / f"goals-{trial}"
        directory.mkdir()
        goal = directory / "main.kf"
        lock = directory / "kforth.solve.lock"
        goal.write_text(source)
        report = local(directory, "solve", goal, "--offline")
        assert "0 HTTP calls" in report and "1 withheld" in report
        original = lock.read_text()
        entry = json.loads(original.splitlines()[1])
        oracle(entry)
        entry["origin"].pop("unix_seconds")
        if first is not None:
            assert entry == first
        first = entry
        print("PASS independent goal", trial, entry["spec"], entry["hash"], entry["origin"]["attempts"])
        local(directory, "check", goal)
        assert "4 passed" in local(directory, "test", goal)
        goal.write_text(source.replace("-> 5", "-> 6"))
        local(directory, "check", goal, failure="stale")
        goal.write_text(source.replace("lo >=", "lo >"))
        local(directory, "check", goal, failure="stale")
        assert lock.read_text() == original
        goal.write_text(source)
        lock.write_text(original.replace(body, "drop drop"))
        local(directory, "check", goal, failure="body hash")
        lock.write_text(original)
        goal.write_text(": hidden ( i32 -- i32 ) dup . ; goal: leak ( i32 -- i32 ) using: hidden T{ 3 leak -> 3 }T ;")
        local(directory, "solve", goal, failure="unsafe")
        payload = "z" * 56000
        goal.write_text('goal: checksum ( String -- i32 ) using: & crc32 nip drop '
                        f'T{{ "{payload}" string checksum -> {signed_crc(payload.encode())} }}T ;')
        (directory / "body").write_text("& crc32 drop " * 3 + "& crc32 nip")
        local(directory, "solve", goal, "--replay", "body", failure="inconclusive")
        assert lock.read_text() == original

    goal.write_text(source + "\ntest: oracle " + " ".join(
        f"T{{ {n} clamp -> {r} }}T" for n, r in zip((5, -3, 99), answer)) + " ;")
    for target in targets:
        args = [compiler, "test", goal]
        if target:
            args.extend(["--target", target])
        got = run(args, directory, "goal replay", timeout=120).decode()
        assert "7 passed, 0 failed" in got and "124 applicable" in got, (target, got)
        assert lock.read_text() == original
        print("PASS verified goal", target or "interpreter", "7 cases, unchanged lock")


def check_contracts(compiler, work, targets=(None, "native", "wasi", *BROWSERS)):
    good = (ROOT / INVENTORY["contracts"]).read_text(encoding="utf-8")
    bad = """: guard ( x i32 -- r i32 ) ensures{ r x 1+ = } ;
: via ( i32 -- i32 ) ' guard execute ;
test: fail T{ 4 via -> 4 }T ;
law: shrink ( v i32 -- i32 ) assume{ v 0> } v 1 < ;
law: none ( v i32 -- i32 ) assume{ v drop 0 } 1 ;
record: Pair ( a i32 b i32 ) ;
law: fields ( p Pair -- i32 ) p Pair.a p Pair.b <= ;
law: random ( n i32 -- i32 ) n -1109970394 <> ;
"""
    path = work / "laws.kf"
    # Draw 182 is the high signed half of SplitMix64(42), 0xbdd73226.
    # The first 181 draws are fixed boundaries. Check individual observations
    # before comparing whole traces, so a common bug cannot earn a pass.
    def verify(text):
        for marker in ("laws.kf:1:28: error at `ensures{`", "laws.kf:2:30: note: called here",
                       "original [2147483647], reduced [1]", "131 discarded, 125 applicable",
                       "vacuous law `none`: 256 discarded", "original [2147483647, 127], reduced [1, 0]",
                       "draw 182, original [-1109970394]", "0 passed, 5 failed"):
            if marker not in text:
                raise AssertionError((marker, text))

    try:
        verify("5 passed, 0 failed")
    except AssertionError:
        print("PASS contract oracle rejected a false success")
    else:
        raise AssertionError("insensitive contract oracle")
    reference = None
    for target in targets:
        args = [compiler, "test", path, "--seed", "42"]
        if target:
            args.extend(["--target", target])
        reversed_bounds = good.replace("-> trap", "-> 0")
        for text in (bad, good, reversed_bounds, bad, ": f ( -- ) requires{ 1 . 1 } ;"):
            path.write_text(text, encoding="utf-8")
            r = subprocess.run(args, cwd=work, text=True, capture_output=True, timeout=120)
            if text == good:
                assert r.returncode == 0 and not r.stderr, r
                assert r.stdout == ("law `inside` v1 --seed 42: 256 attempted, 132 discarded, "
                                    "124 applicable\n3 passed, 0 failed\n"), r
            elif text == reversed_bounds:
                assert r.returncode == 1 and not r.stdout, r
                for marker in ("laws.kf:3:5: error at `requires{`", "laws.kf:9:14: note: called here",
                               "precondition failed", "2 passed, 1 failed"):
                    assert marker in r.stderr, r
            elif text == bad:
                assert r.returncode == 1 and not r.stdout, r
                verify(r.stderr)
                if reference is None:
                    reference = r.stderr
                assert reference == r.stderr, (target, reference, r.stderr)
            else:
                assert r.returncode == 1 and "impure" in r.stderr and "attempted" not in r.stderr, r
        print(f"PASS contracts {target or 'interpreter'}: --seed 42, 5 faults, 3 passes, bounds site, replay, purity")

    exported = """7 variable saved
: write ( x i32 -- r i32 ) requires{ x 0> } ensures{ r x <> } 9 saved ! 65 emit ;
export : call ( i32 -- i32 ) ' write execute ;
export : read ( -- i32 ) saved @ ;
: main ( -- i32 ) 3 call ;
"""
    path.write_text(exported, encoding="utf-8")
    for host in filter(None, targets):
        for flags in ([], ["--contracts=trap"], ["--contracts=off"]):
            artifact = run([compiler, "build", path, "--target", host, *flags], work,
                           "contract build", timeout=120, env=build_env(host, work)).decode().strip()
            checked = flags == ["--contracts=trap"]
            if host in BROWSERS:
                js = r"""
const assert = require("node:assert/strict");
const bytes = require("node:fs").readFileSync(process.argv[1]);
const e = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
assert(!Object.keys(e).some(k => k.startsWith("__kf_test")));
assert.equal(e.read(), 7);
if (process.argv[2] === "trap") {
    for (const [arg, site] of [[0, process.argv[3]], [3, process.argv[4]]]) {
        assert.throws(() => e.call(arg), WebAssembly.RuntimeError);
        assert.equal(e.__kf_contract(), Number(site) + 1);
        assert.equal(e.__kf_call(), Number(process.argv[5]) + 1);
        assert.equal(e.__kf_output_len(), 0);
        assert.equal(e.read(), 7);
        assert.equal(e.__kf_contract(), 0);
    }
} else {
    assert.equal(e.__kf_contract, undefined);
    assert.equal(e.call(3), 3);
    assert.equal(e.__kf_output_len(), 1);
    assert.equal(e.read(), 9);
}"""
                run(["node", "-e", js, artifact, "trap" if checked else "off",
                     *[str(exported.index(s)) for s in ("requires{", "ensures{", "execute")]],
                    work, "contract export")
            else:
                cmd = ["wasmtime", "run", artifact] if host == "wasi" else [artifact]
                r = subprocess.run(cmd, cwd=work, capture_output=True, timeout=20)
                if checked:
                    assert r.returncode and not r.stdout and b"postcondition failed" in r.stderr, r
                else:
                    assert (r.returncode, r.stdout, r.stderr) == (0, b"A", b"result: 3\n"), r
            print(f"PASS {host} {flags or ['default']} contract publication")


def main():
    print(run(["rustc", "-Vv"], ROOT, "startup").decode().strip())
    compiler = build_compiler()
    cases = portable_cases()
    rejected, expected = inventory(cases)
    compare_plans(cases)
    omitted = ("tests/fixtures/output-trap.kf", "wasm-direct")
    try:
        require_exact("browser runs", expected, expected - {omitted})
    except RuntimeError as error:
        if str(error) != f"browser runs: missing {[omitted]}, extra []":
            raise
        print(f"PASS omission control caught {error}")
    else:
        raise RuntimeError("missed omission control")
    completed = set()
    failed = False
    with tempfile.TemporaryDirectory(prefix="kforth-hosts-") as tmp:
        work = Path(tmp).resolve()
        check_goals(compiler, work)
        check_contracts(compiler, work)
        check_assertions(compiler, work)
        check_rejections(compiler, work, rejected, completed)
        check_projects(compiler, work)
        check_checksum(compiler, work)
        check_task_order(compiler, work)
        # Also exercise the non-main exports on command-only hosts.
        for source, entry, expected_value in [
            ("examples/sequence-sum.kf", "empty", 0),
            ("examples/sequence-sum.kf", "order", 368),
            ("examples/word-frequency.kf", "tea", 1),
            ("examples/word-frequency.kf", "first-count", 2),
        ]:
            body, marker, _ = (ROOT / source).read_text(encoding="utf-8").rpartition(": main ")
            assert marker, source
            probe = work / "entry.kf"
            probe.write_text(body + f": main ( -- i32 ) {entry} ;\n", encoding="utf-8")
            for host in ("native", "wasi"):
                result = check_host(compiler, host, work, source, expected_value, [], caller=probe)
                print(f"PASS {host} {source} {entry}: {result}")
        source = (ROOT / "examples/dispatch.kf").read_text()
        alternate = work / "zero.kf"
        alternate.write_text(source.replace("1 dispatch ;", "0 dispatch ;"))
        for host in ["native", "wasi"]:
            result = check_host(compiler, host, work, alternate, 3, [])
            print(f"PASS {host} dispatch with flag zero: {result}")
        duplicate = work / "duplicate.kf"
        duplicate.write_text(source + "\n9 make adder ADD-42\n")
        error = subprocess.run([compiler, "check", duplicate], cwd=work, capture_output=True)
        assert error.returncode == 1 and b"duplicate" in error.stderr
        print("PASS compiled dictionary rejects case-folded redefinition")
        tasks = (ROOT / "tests/fixtures/task-failure.kf").read_text()
        for case, reason in [("blocked", "channel deadlock"), ("closed", "receiver closed"),
                             ("excess", 0), ("65 limit", 0)]:
            probe = work / "probe.kf"
            probe.write_text(tasks.replace("0 risky ;", f"{case} ;"))
            for host in ["native", "wasi"]:
                result = check_host(compiler, host, work, probe, reason, [])
                print(f"PASS {host} {case}: {result}")
        print("Native uses up to two threads by default. Compiled Wasm and WASI run cooperatively.")
        for source, answer, calls in cases:
            for host in ("native", "wasi", *BROWSERS):
                try:
                    result = check_host(compiler, host, work, source, answer, calls)
                    if host in BROWSERS:
                        completed.add((source, host))
                    print(f"PASS {host} {source}: {result}")
                except RuntimeError as error:
                    failed = True
                    print(f"FAIL {host} {source}: {error}", file=sys.stderr)
    require_exact("browser runs", expected, completed)
    print(f"PASS {len(completed)} browser runs for {len(cases)} programs, {len(rejected)} rejections and one UI exclusion")
    return int(failed)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except RuntimeError as error:
        sys.exit(f"FAIL {error}")
