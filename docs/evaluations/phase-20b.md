# Phase 20B · Contract and law conformance

All five runners agreed on the [ordered bounds example](../../examples/contracts.kf), the location of each deliberate contract failure, the seeded integer and record counterexamples and the vacuous law. These are public, synthetic checks. They do not estimate future synthesis accuracy.

[Host oracle](../../tests/hosts.py) · [Playground controls](../../tests/compiler_workers.py) · [LSP transcript](../../tests/lsp.rs) · [Lessons 111–121](../learning/phase-20b.md)

## Reproduce the observations

Use the [five commands](../development.md#replay-a-law) at seed 42. Run `python3 -u tests/hosts.py` to exercise the positive and negative cases in fresh temporary directories. The oracle first rejects a fabricated success. Then it runs the failing source, the good example, a reversed-bounds mismatch, the failing source again and an impure clause at the same path. It checks the results against individual expectations before comparing complete stderr across targets and replays.

| Target | Passing sample | Reversed bounds | Failing sample, both runs | Impure clause |
| --- | --- | --- | --- | --- |
| Interpreter | 3 of 3 | 3:5, call 9:14 | 5 of 5 caught | Rejected |
| Native via Rust | 3 of 3 | 3:5, call 9:14 | 5 of 5 caught | Rejected |
| WASI via Rust | 3 of 3 | 3:5, call 9:14 | 5 of 5 caught | Rejected |
| Wasm via Rust | 3 of 3 | 3:5, call 9:14 | 5 of 5 caught | Rejected |
| Direct Wasm | 3 of 3 | 3:5, call 9:14 | 5 of 5 caught | Rejected |

The two hand-written assertions and `inside` pass. The law attempts 256 draws, discards 132 and checks 124. Changing `-> trap` to `-> 0` exposes the exact precondition site. The separate five-fault source in `check_contracts` has the following expected observations.

1. The indirect call fails `ensures{` at line 1, column 28. The related `execute` is at line 2, column 30.
2. Positive integers smaller than one have a counterexample on draw 2. The maximum integer reduces to `[1]`. The assumption discards 131 and admits 125.
3. The false assumption discards all 256. The law fails as vacuous. Separate batch controls accept 230 discards and reject 231.
4. The pair `[2147483647, 127]` violates ascending order. Revisiting the first coordinate after reducing the second yields `[1, 0]`.
5. The first pseudorandom integer follows 181 fixed values. At seed 42 the high half is `0xbdd73226`, or −1109970394. A law excluding only that value fails on draw 182 and cannot shrink.

The guest reports a stack or a trap, never a verdict. A launch error or timeout fails the run. A second seed-7 probe combining UTF-8 owner inspection, an integer loop, typed dispatch and a record of two points passed all seven checks on every route. The generator and comparison are shared, so cross-host agreement alone cannot establish that the specification is correct.

## Publication and editor controls

On both Wasm implementations the export harness calls a writer through a token, then a reader on the **same instance**. With `--contracts=trap` both a failed precondition and a failed guarantee preserve 7 and publish no bytes. Both default and explicit off return 3, save 9 and publish A. Neither ordinary build exposes test functions. Native and WASI in trap mode fail before publishing A. The off builds print A and report 3. Generated Rust source and direct Wasm bytes for the erasure fixture match their unannotated equivalents.

The offline browser retained 12 through editing, replay and cancellation, then returned 13. At 320 and 1280 pixels the seed-selection fallback worked when the clipboard API was unavailable. At 360 pixels the worker tests held an obsolete result, edited the document and delivered it late. The obsolete report stayed hidden. Keyboard actions reached both the clause and the caller. The LSP transcript includes CRLF, an emoji, an explicit run, a stale command, a repair and a static one-flag error. The debugger regression measures the stack during entry, body and exit. The Zed extension and grammar were built and tested separately. A live Zed session with this revision was outside these automated checks.

## Environment and scope

Local Linux x86-64, Rust 1.100.1, Node 24.22.3, Wasmtime 36.0.6, Chromium 156.0.8078.79 and Tree-sitter 0.25.10. The implementation and controls through `390d1ca` were checked with the following commands.

- `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked --no-fail-fast -j 3` and `cargo check --locked --lib --target wasm32-wasip1` passed. The workspace ran 368 tests.
- `python3 -u tests/hosts.py` completed 182 browser runs for 70 programs, 20 rejected inputs and one UI exclusion. It retains the nine previously documented resource-limit differences. After the debugger fix and extra range assertion the Phase 20B controls were run again on the final compiler.
- `python3 -u tests/browser.py` passed with the final Wasm engine. `node tests/perf/perf.test.mjs` passed seven checks and `python3 tests/installer.py -v` passed six.
- `cargo test --locked --manifest-path editors/zed/Cargo.toml` passed four tests. The extension built for `wasm32-wasip2`. All three grammar examples and 39 source files parsed. The extension’s remote grammar pin is unchanged.
- The 11 lesson exercises, four public practice items and their counterexamples were checked separately. The [language reference](../tech-direction/prototype-contract.md#contracts-and-laws) covers the 1,000-field input limit and 256-candidate shrink budget. A reduced witness need not be globally minimal.

SHA-256 of `examples/contracts.kf` is `0a218b87e18f2201788e30366b05e1caca9860fbfbf29a8457bd81ae978091c1`. The five-fault source in `tests/hosts.py` hashes to `e0dcf5d41c516752310e6f3a5c553f43ff3c8874f1a98cef620ed54487f8388b`. Keep the input text, seed, generator version and target with any new divergence.
