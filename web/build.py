"""Build the static playground and notebook, plus their single-file editions."""
from base64 import b64encode
import json
from pathlib import Path
import shutil
import tempfile
import subprocess

WEB = Path(__file__).resolve().parent
OUT = WEB.parent / "target" / "playground"


def standalone(module, page="index", entry="app", stylesheet="style", output="kforth"):
    """Keep the normal ES modules, resolving each dependency to an embedded URL."""
    def url(mime, data):
        return f"data:{mime};base64,{b64encode(data).decode('ascii')}"

    html = (OUT / f"{page}.html").read_text(encoding="utf-8")
    for image in WEB.glob("*.svg"):
        html = html.replace(f"./{image.name}", url("image/svg+xml", image.read_bytes()))
    html = html.replace(f"./{stylesheet}.css", url("text/css", (WEB / f"{stylesheet}.css").read_bytes()))
    app = (WEB / f"{entry}.js").read_text(encoding="utf-8")
    for file in WEB.glob("*.js"):
        if f"./{file.name}" not in app:
            continue
        js = file.read_text(encoding="utf-8")
        if file.name == "engine.js":
            js = js.replace("./kforth.wasm", url("application/wasm", module.read_bytes()))
        app = app.replace(f"./{file.name}", url("text/javascript", js.encode()))
    html = html.replace(f'<script type="module" src="./{entry}.js"></script>',
                        f'<script type="module">{app}</script>')
    (OUT.parent / f"{output}.html").write_text(html, encoding="utf-8")


def build():
    messages = subprocess.check_output([
        "cargo", "build", "--frozen", "--release", "--example", "kforth_web",
        "--target", "wasm32-unknown-unknown", "--message-format=json-render-diagnostics",
    ], cwd=WEB.parent, text=True)
    results = (json.loads(line) for line in messages.splitlines())
    module, = [Path(name) for result in results if result.get("target", {}).get("name") == "kforth_web"
               for name in result.get("filenames", []) if name.endswith(".wasm")]
    OUT.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(module, OUT / "kforth.wasm")
    for path in WEB.iterdir():
        if path.suffix in {".html", ".css", ".js", ".svg"}:
            shutil.copyfile(path, OUT / path.name)
    # Use the same caller and libraries that the native and WASI tests compile.
    project = WEB.parent / "examples/library"
    files = {name: (project / name).read_text(encoding="utf-8")
             for name in ("combined.kf", "base.kf", "double.kf", "triple.kf")}
    # Build both samples with the real encoder. Preserve exact LF/CRLF bytes
    # when embedding them and the separately reviewed example lock in JSON.
    files["kforth.lock"] = (project / "kforth.lock").read_bytes().decode()
    with tempfile.TemporaryDirectory() as tmp:
        for name in ("combined", "difference"):
            out = Path(tmp) / (name + ".kfb")
            subprocess.run(["cargo", "run", "--quiet", "--locked", "--example", "bundle",
                            "--", "pack", project / "kforth.lock", project / (name + ".kf"),
                            out, "scale-double,scale-triple", project / "base.kfp",
                            project / "double.kfp", project / "triple.kfp"],
                           cwd=WEB.parent, check=True)
            files[out.name] = out.read_bytes().decode()
    files["tasks.kf"] = (project.parent / "tasks.kf").read_text(encoding="utf-8") + "\nmain\n"
    for name in ("numeric.kf", "text.kf", "bytes.kf", "sequences.kf", "maps.kf"):
        files[name] = (WEB.parent / "stdlib" / name).read_text(encoding="utf-8")
    for name in ("goal.kf", "contracts.kf", "counter.kf", "grid.kf", "marker.kf", "clamp.kf", "ranges.kf",
                 "sequence-demo.kf", "map-demo.kf", "sequence-sum.kf", "word-frequency.kf"):
        files[name] = (project.parent / name).read_text(encoding="utf-8")
    index = OUT / "index.html"
    payload = json.dumps(files).replace("<", r"\u003c")
    index.write_text(index.read_text(encoding="utf-8").replace("<!--library-demo-->", payload),
                     encoding="utf-8")
    notice = (WEB.parent / "src/bindings/NOTICE").read_text(encoding="utf-8")
    notebook = OUT / "notebook.html"
    lesson_libs = json.dumps({name: files[f"{name}.kf"] for name in ("text", "maps")}).replace("<", r"\u003c")
    notebook.write_text(notebook.read_text(encoding="utf-8").replace("<!--lesson-libraries-->", lesson_libs),
                        encoding="utf-8")
    for page in ("index.html", "notebook.html"):
        with (OUT / page).open("a", encoding="utf-8") as html:
            html.write(f"\n<!--\n{notice}\n-->\n")
    lesson_page = (OUT / "notebook.html").read_text(encoding="utf-8")
    (OUT / "learn.html").write_text(
        lesson_page.replace("<body>", '<body data-home="path">').replace('<main id="start">', '<main id="start" hidden>'),
        encoding="utf-8",
    )
    standalone(module)
    # The standalone playground travels on its own. The static edition has the course beside it.
    index.write_text(index.read_text(encoding="utf-8").replace(
        "<!--learning-path-->", '<p>New to knotforth? <a href="./learn.html">Open the live learning path</a>.</p>'),
        encoding="utf-8")
    standalone(module, "notebook", "notebook", "notebook", "kforth-notebook")
    standalone(module, "learn", "notebook", "notebook", "kforth-learn")
    print(f"Built {OUT} ({module.stat().st_size:,} bytes of Wasm)")


if __name__ == "__main__":
    build()
