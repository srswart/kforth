# knotforth for Zed

Follow the [installation and walkthrough](../../docs/tech-direction/zed.md). Select this directory with **Install Dev Extension**. Zed compiles the Rust client component and fetches the pinned [Tree-sitter grammar](../tree-sitter-kforth). Only knotforth performs stack and ownership checks.

## Developer checks

Run from the repository root with stable Rust and Tree-sitter CLI 0.25.10.

```sh
cargo test --locked --manifest-path editors/zed/Cargo.toml
cargo build --locked --release --target wasm32-wasip2 --manifest-path editors/zed/Cargo.toml
cargo test --locked --test dap
python3 tests/installer.py -v
cd editors/tree-sitter-kforth
tree-sitter generate
tree-sitter test
```

After a grammar change, commit the generated `src/parser.c` and `src/tree_sitter/parser.h` with the grammar, then point the grammar revision in `extension.toml` at that commit. Zed builds from this revision using WASI SDK. The root compiler build stays independent of the extension SDK.
