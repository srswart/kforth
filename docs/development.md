# Working on kforth

Use stable Rust with Cargo and a native linker. Development on Linux used rustc and Cargo 1.100.1. The compiler package has no third-party dependencies.

```sh
cargo build --locked
cargo run -- --help
cargo test --locked
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

The executable reads one UTF-8 file. It writes diagnostics to stderr and exits with status 1 on errors. Help and successful checks exit with status 0. The default build target is native. The `build` command recognizes all three planned targets and reports that code generation is unavailable.

## Preparing for Phase 2

The compiler runs on your development machine. The additional Rust targets below are for the programs it will generate.

```sh
rustup target add wasm32-unknown-unknown wasm32-wasip1
```

The [host tests](tech-direction/prototype-contract.md#build-and-host-contract) will need Wasmtime for WASI Preview 1 commands and a headless browser for JavaScript calls into browser WebAssembly modules. Phase 1 checks source without these tools.
