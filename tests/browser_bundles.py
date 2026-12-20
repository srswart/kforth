"""Use actual CLI bundles, file pickers and downloads with the network disabled."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

from compiler_exports import check_saved_call
from hosts import ROOT, build_compiler


def check_bundles(browser):
    compiler = build_compiler()
    html = (ROOT / "target/kforth.html").read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory() as tmp:
        lab = Path(tmp)
        source = lab / "checkout"
        shutil.copytree(ROOT / "examples/library", source)
        lock = lab / "trusted.lock"
        shutil.copyfile(source / "kforth.lock", lock)

        def cli(*args, stdin=None):
            p = subprocess.run([compiler, *args], cwd=lab, capture_output=True, input=stdin,
                               env=dict(os.environ, PATH="", CARGO_HOME=str(lab / "empty")), timeout=25)
            assert p.returncode == 0 and not p.stderr, p
            return p.stdout

        for name in ("combined", "difference"):
            cli("project", "init", name, f"../checkout/{name}.kf")
            cli("project", "add", name, "../checkout/double.kfp", "../checkout/triple.kfp")
            cli("project", "add", name, "--dependency", "../checkout/base.kfp")
            assert cli("project", "lock", name) == lock.read_bytes()
            cli("project", "bundle", name, name + ".kfb")
        # A textarea normalizes CRLF. Unedited source downloads must preserve it.
        base = source / "base.kf"
        lf = base.read_bytes()
        crlf = lf.replace(b"\n", b"\r\n")
        base.write_bytes(crlf)
        cli("project", "update", source)
        cli("project", "bundle", source, "windows.kfb")
        shutil.copyfile(source / "kforth.lock", lab / "windows.lock")
        base.write_bytes(lf)
        # A valid CLI bundle can exceed the smaller combined editor limit.
        (source / "combined.kf").write_bytes((source / "combined.kf").read_bytes().ljust(65536))
        cli("project", "bundle", "combined", "large.kfb")
        shutil.rmtree(source)
        for width, name, answer in [(1280, "combined", 20), (320, "difference", 4)]:
            archive = lab / (name + ".kfb")
            with browser.new_page(offline=True, has_touch=width == 320,
                                  viewport={"width": width, "height": 800}) as page:
                requests = []
                page.on("request", lambda r: requests.append(r.url) if r.url.startswith("http") else None)
                page.set_default_timeout(7000)
                page.set_content(html)
                page.wait_for_selector('#status[data-state="ready"]')
                def press(selector):
                    b = page.locator(selector)
                    b.tap() if width == 320 else b.click()

                def enter(text):
                    page.fill("#command", text)
                    press("#prompt button")
                    return page.locator("#log pre").last.text_content()

                def upload(bundle, trusted=lock):
                    page.set_input_files("#bundle-file", bundle)
                    page.set_input_files("#bundle-lock", trusted)
                    press("#open-bundle")

                def download(selector):
                    with page.expect_download() as event:
                        press(selector)
                    return event.value.path().read_bytes()

                press("#libraries")
                upload(archive)
                page.wait_for_selector("#bundle-info")
                for part in ["scale-base", "scale-double", "scale-triple", "1.0.0"]:
                    assert part in page.inner_text("#bundle-info")
                assert page.locator("#library-list summary").count() == 3
                assert page.eval_on_selector("#library-dialog", "e => e.scrollWidth <= e.clientWidth")
                assert download("#save-lock") == lock.read_bytes()
                original = download("#save-bundle")
                assert original == archive.read_bytes()
                returned = lab / "returned.kfb"
                returned.write_bytes(original)
                opts = ["--bundle", returned, "--lock", lock]
                assert cli("project", "inspect", *opts) == lock.read_bytes()
                assert cli("repl", *opts, stdin=b"main\n") == f"[ {answer} ]\n".encode()
                press("#close-libs")
                press("#run")
                assert page.locator("#stack .value").all_inner_texts() == [str(answer)]
                assert "direct" in enter("use: Base")
                assert "Double::scale" in enter("4 ' Double::scale")
                press("#compile")
                page.wait_for_selector('#build[data-state="ready"]')
                wasm = download("#download-wasm")
                reference = cli("build", *opts, "--target", "wasm-direct").decode().strip()
                assert wasm == Path(reference).read_bytes()
                check_saved_call(browser, wasm, name, [4], answer, "")
                root = page.input_value("#source")
                press("#libraries")
                start = original.index(b"file sources/scale-base/base.kf ")
                end = original.index(b"file sources/scale-double/", start)
                for bad, message in [
                    (original.replace(b"Factor.n *", b"Factor.n +"), "checksum"),
                    (original[:start] + original[end:], "base.kf"),
                ]:
                    broken = lab / "bad.kfb"
                    broken.write_bytes(bad)
                    upload(broken)
                    page.wait_for_function("s => document.querySelector('#bundle-error').textContent.includes(s)", arg=message)
                    assert message in page.inner_text("#bundle-error")
                    assert page.input_value("#source") == root
                    assert download("#save-bundle") == original
                upload(archive, archive)
                page.wait_for_function("document.querySelector('#bundle-error').textContent.includes('lock')")
                press("#close-libs")
                assert download("#download-wasm") == wasm
                assert enter("execute") == f"[ {answer}, 8 ]"
                press("#libraries")
                press("#library-list details:first-child summary")
                press("#library-list .edit-library >> nth=0")
                page.fill("#source", page.input_value("#source") + "\n")
                assert not page.locator("#download-wasm").count()
                press("#compile")
                page.wait_for_selector('#build[data-state="error"]')
                assert "changed" in page.inner_text("#build")
                press("#run")
                assert "changed" in page.locator("#log pre").last.text_content()
                press("#libraries")
                assert page.is_disabled("#save-bundle")
                press("#restore-bundle")
                assert download("#save-bundle") == original
                press("#close-libs")
                page.fill("#source", "use: Base\n" + root)
                press("#compile")
                page.wait_for_function("document.querySelector('#build').textContent.includes('direct')")
                page.fill("#source", root.replace("4 " + name, "5 " + name))
                press("#libraries")
                returned.write_bytes(download("#save-bundle"))
                assert cli("repl", *opts, stdin=b"main\n") == f"[ {answer * 5 // 4} ]\n".encode()
                upload(lab / "large.kfb")
                page.wait_for_function("document.querySelector('#bundle-error').textContent.includes('64 KiB')")
                assert download("#save-bundle") == returned.read_bytes()

                # Hold an older, valid choice until another project is installed.
                page.evaluate("""() => {
                    const read = File.prototype.arrayBuffer;
                    File.prototype.arrayBuffer = function() {
                        if (!this.name.endsWith(".kfb")) return read.call(this);
                        File.prototype.arrayBuffer = read;
                        return new Promise(resolve => {
                            window.finishRead = async () => {
                                resolve(await read.call(this));
                                await new Promise(done => setTimeout(done, 0));
                            };
                        });
                    };
                }""")
                upload(archive)
                page.wait_for_function("typeof finishRead === 'function'")
                other = "difference" if name == "combined" else "combined"
                press(f'[data-bundle="{other}.kfb"]')
                page.evaluate("async () => { await finishRead(); }")
                assert download("#save-bundle") == (lab / f"{other}.kfb").read_bytes()
                press("#close-libs")
                assert enter(".s") == f"[ {answer}, 8 ]"
                press("#run")
                assert page.locator("#stack .value").all_inner_texts() == [str(24 - answer)]
                press("#libraries")
                upload(lab / "windows.kfb", lab / "windows.lock")
                page.wait_for_function("document.querySelector('#bundle-file').files.length === 0")
                assert download("#save-bundle") == (lab / "windows.kfb").read_bytes()
                press("#library-list details:first-child summary")
                press("#library-list .edit-library >> nth=0")
                assert download("#save") == crlf
                assert not requests, requests
                print(f"PASS offline {width}px {name}(4) = {answer}, CLI round trip, saved token and edits")
