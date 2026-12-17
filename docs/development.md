# Working on kforth

Use stable Rust with Cargo and a native linker. Development on Linux used rustc and Cargo 1.100.1. The compiler uses `serde_json` to read Cargo build messages. The generated Rust packages have no third-party dependencies.

```sh
cargo build --locked
cargo run -- --help
cargo run -- check examples/math.kf
cargo test --locked
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

The executable reads one UTF-8 file. It writes diagnostics to stderr and exits with status 1 on errors. Help, successful checks and successful builds exit with status 0.

## Try the Phase 1 checker

Run `check` directly to verify source without invoking Cargo or rustc.

```sh
./target/debug/kforth check examples/math.kf
# Checked examples/math.kf (3 words)

./target/debug/kforth check tests/fixtures/underflow.kf
# tests/fixtures/underflow.kf:2:9: error at `*`: stack underflow in `broken`: need 2, found 1
```

The [math example](../examples/math.kf) declares `square`, `calculate` and `main` in dependency order. The checker verifies the number of values each word consumes and returns. It accepts `i32` signatures, signed integer literals, `+`, `*`, `dup`, `swap`, `drop` and calls to earlier words. You can check a library without defining `main`.

The Rust API `kforth::check(source)` returns a checked module or a diagnostic with a byte span. The CLI displays one-based line and character positions. Use `kforth::syntax::parse(source)` to inspect syntax alone, including the [text example](../tests/fixtures/text.kf). The checker currently rejects strings and borrows pending Phase 3.

## Build and run the math example

`build` defaults to native. It checks the source, generates Rust, runs Cargo offline in release mode and prints a single artifact path. Run the commands below from the repository root.

```sh
native=$(./target/debug/kforth build examples/math.kf)
"$native"
# 49

rustup target add wasm32-unknown-unknown wasm32-wasip1
wasm=$(./target/debug/kforth build examples/math.kf --target wasm)
wasi=$(./target/debug/kforth build examples/math.kf --target wasi)
wasmtime run "$wasi"
# 49
```

Native and WASI commands require a private `main ( -- i32 )` and print its return value. Browser modules require at least one exported word. To use the browser artifact, pass its bytes to JavaScript as a `Uint8Array` or `ArrayBuffer`.

```js
const { instance } = await WebAssembly.instantiate(bytes, {});
console.log(instance.exports.square(12));      // 144
console.log(instance.exports.calculate(3, 4)); // 49
```

Each build stores its generated `Cargo.toml` and `program.rs` under `target/kforth/<source-id>/<target>/` relative to the current directory. The ID hashes the canonical input path, keeping equally named files apart. Builds for the same input and target share a lock. Use the printed path after a successful exit. Older artifacts may still be on disk after a failure.

The [Rust backend](../src/backend/mod.rs) gives each word an internal numeric name and maps checked values to locals. Addition and multiplication wrap at 32 bits. Browser wrappers use the original export names, excluding runtime symbols such as `memory`, `_start` and names beginning with `__`. The Rust API `kforth::backend::emit` returns the package contents without writing files.

## Test all three hosts

Install [Wasmtime](https://wasmtime.dev/) on your search path. Use Python 3.10 or newer with Playwright and headless Chromium. The [CI workflow](../.github/workflows/kforth.yml) includes the Linux setup. A local virtual environment can live under the ignored target directory.

```sh
python3 -m venv target/host-env
. target/host-env/bin/activate
python3 -m pip install playwright==1.62.0
python3 -m playwright install chromium
```

Run the entire suite with one command after setup.

```sh
python3 tests/hosts.py
```

Set `CHROMIUM` or `WASMTIME` to an executable path to use an existing installation. The [suite](../tests/hosts.py) builds fresh artifacts in a temporary directory, checks the exact stdout of both commands and calls both exports in a fresh browser page. Browser imports, missing runners, timeouts, failed builds, traps and incorrect answers fail the run. Host prerequisites are separate from the ordinary Rust tests.

## CFUNote

CFUNote attaches context to individual source lines. The [agent instructions](../AGENTS.md) describe when to add notes. If `cfunote` is missing on Linux x86-64 or Arm64, run these commands from the repository root in the current shell. They use the bundled release and verify its checksums.

```sh
mkdir -p target
cfu_dir=$(mktemp -d "$PWD/target/cfunote.XXXXXXXX")
tar -xzf "dist/cfunote-0.1.0-linux-$(uname -m).tar.gz" -C "$cfu_dir" --strip-components=1 &&
  (cd "$cfu_dir" && sha256sum --check SHA256SUMS) &&
  export PATH="$cfu_dir:$PATH"
cfunote status
```

Use `cfunote list src/checker/mod.rs` for one file or `cfunote list --where "advance:ADV-CHECKER-001"` for one advance. A current note still matches its passage. Human affirmation is separate.

Git stores annotations in `refs/notes/cfunote`, which a normal branch checkout does not bring along. The [Phase 1 and 2 import data](../arrive/evidence/ADV-CORE-003.json) records the original claims against revision `57f31b3`. In a fresh clone without that ref, read this file as historical evidence. For local reconstruction, first verify that the five quoted files and linked files match that revision. Only then run `cfunote import arrive/evidence/ADV-CORE-003.json --agent` and check `cfunote status`. A reconstruction creates new local notes with their own IDs and timestamps. It cannot recover later edits, withdrawals or human reviews.
