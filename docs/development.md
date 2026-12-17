# Working on kforth

Use stable Rust with Cargo and a native linker. Development on Linux used rustc and Cargo 1.100.1. The compiler package has no third-party dependencies.

```sh
cargo build --locked
cargo run -- --help
cargo run -- check examples/math.kf
cargo test --locked
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

The executable reads one UTF-8 file. It writes diagnostics to stderr and exits with status 1 on errors. Help and successful checks exit with status 0. The default build target is native. The `build` command recognizes all three planned targets and reports that code generation is unavailable.

## Try the Phase 1 checker

After building, run the binary directly. It does not invoke Cargo or rustc.

```sh
./target/debug/kforth check examples/math.kf
# Checked examples/math.kf (3 words)

./target/debug/kforth check tests/fixtures/underflow.kf
# tests/fixtures/underflow.kf:2:9: error at `*`: stack underflow in `broken`: need 2, found 1
```

The [math example](../examples/math.kf) declares `square`, `calculate` and `main` in dependency order. The checker verifies the number of values each word consumes and returns. It accepts `i32` signatures, signed integer literals, `+`, `*`, `dup`, `swap`, `drop` and calls to earlier words. You can check a library without defining `main`.

The Rust API `kforth::check(source)` returns a checked module or a diagnostic with a byte span. The CLI displays one-based line and character positions. Use `kforth::syntax::parse(source)` to inspect syntax alone, including the [text example](../tests/fixtures/text.kf). The checker currently rejects strings and borrows pending Phase 3.

## Preparing for Phase 2

The compiler runs on your development machine. The additional Rust targets below are for the programs it will generate.

```sh
rustup target add wasm32-unknown-unknown wasm32-wasip1
```

The [host tests](tech-direction/prototype-contract.md#build-and-host-contract) will need Wasmtime for WASI Preview 1 commands and a headless browser for JavaScript calls into browser WebAssembly modules. Phase 1 checks source without these tools.
