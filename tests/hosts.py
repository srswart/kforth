"""Build fresh copies of math.kf and require every host to execute them."""

import asyncio
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
EXAMPLE = ROOT / "examples" / "math.kf"
EXPECTED = 49


def run(args, cwd, stage, timeout=30):
    try:
        result = subprocess.run(args, cwd=cwd, capture_output=True, timeout=timeout)
    except (OSError, subprocess.TimeoutExpired) as error:
        raise RuntimeError(f"{stage}: {error}") from error
    if result.returncode:
        detail = result.stderr.decode(errors="replace").strip()
        if result.returncode < 0 or "wasm trap" in detail:
            stage = "trap"
        raise RuntimeError(f"{stage}: exit {result.returncode} {detail}")
    return result.stdout


def build_compiler():
    messages = run(
        ["cargo", "build", "--locked", "--message-format=json-render-diagnostics"],
        ROOT, "compiler build", timeout=180,
    )
    for line in messages.splitlines():
        msg = json.loads(line)
        if msg["reason"] == "compiler-artifact" and msg["target"]["name"] == "kforth" and msg["executable"]:
            return Path(msg["executable"])
    raise RuntimeError("compiler build: Cargo returned no kforth binary")


def command(path, host, work):
    args = [path]
    if host == "wasi":
        runner = os.environ.get("WASMTIME", "wasmtime")
        print(run([runner, "--version"], work, "startup").decode().strip())
        args = [runner, "run", path]
    output = run(args, work, "execution")
    expected = f"{EXPECTED}\n".encode()
    if output != expected:
        raise RuntimeError(f"wrong answer: expected {expected!r}, got {output!r}")
    return f"stdout = {output!r}"


async def browser(path):
    from playwright.async_api import async_playwright

    async with async_playwright() as playwright:
        chromium = await playwright.chromium.launch(
            headless=True, executable_path=os.environ.get("CHROMIUM")
        )
        try:
            print("Chromium", chromium.version)
            page = await chromium.new_page()
            result = await page.evaluate(
                """async bytes => {
                    const module = await WebAssembly.compile(new Uint8Array(bytes));
                    if (WebAssembly.Module.imports(module).length)
                        throw new Error("unexpected browser imports");
                    const {exports} = await WebAssembly.instantiate(module, {});
                    return [exports.square(12), exports.calculate(3, 4)];
                }""",
                list(path.read_bytes()),
            )
            if result != [144, EXPECTED]:
                raise RuntimeError(f"wrong answer: expected [144, {EXPECTED}], got {result}")
            return f"square(12) = {result[0]}, calculate(3, 4) = {result[1]}, no imports"
        finally:
            await chromium.close()


def check_host(compiler, host, work):
    raw = run([compiler, "build", EXAMPLE, "--target", host], work, "build", timeout=120)
    path = Path(raw.decode().rstrip("\r\n"))
    if not path.is_file() or not path.resolve().is_relative_to(work / "target" / "kforth"):
        raise RuntimeError(f"build: unexpected artifact path {path}")
    if host != "wasm":
        return command(path, host, work)
    try:
        return asyncio.run(asyncio.wait_for(browser(path), timeout=45))
    except RuntimeError:
        raise
    except Exception as error:
        stage = "trap" if "RuntimeError:" in str(error) else "browser startup or instantiation"
        raise RuntimeError(f"{stage}: {error!r}") from error


def main():
    print(run(["rustc", "-Vv"], ROOT, "startup").decode().strip())
    compiler = build_compiler()
    failed = False
    with tempfile.TemporaryDirectory(prefix="kforth-hosts-") as tmp:
        for host in ["native", "wasm", "wasi"]:
            try:
                result = check_host(compiler, host, Path(tmp).resolve())
                print(f"PASS {host}: {result}")
            except RuntimeError as error:
                failed = True
                print(f"FAIL {host}: {error}", file=sys.stderr)
    return int(failed)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except RuntimeError as error:
        sys.exit(f"FAIL {error}")
