# Phase 20A · Assertion conformance

All five runners passed the same [15 assertions](../../examples/assertions.kf). Each then caught all three deliberate faults and passed the original suite again at the same path. An invalid word or an underflow behind `trap` failed before execution on every path.

[Host automation](../../tests/hosts.py) · [Browser checks](../../tests/browser.py) · [Lessons 104–110](../learning/phase-20a.md) · [Design review](../tech-direction/specifications-and-synthesis.md#evidence-review-before-implementation)

## Procedure and results

The expected integers come from hand calculations. Examples include a square, an ordered pair, a shared UTF-8 loan, a generic identity, a task, a saved value and a depth query. Additional cases write a cell, print a character, modify a buffer before a division error and exhaust the guest instruction budget. Each expression starts with independent state. A subsequent successful case checks recovery.

| Runner | Original | Mutated | Restored | Static errors caught |
| --- | ---: | ---: | ---: | ---: |
| Interpreter | 15/15 | 12/15 | 15/15 | 2/2 |
| Native via Rust | 15/15 | 12/15 | 15/15 | 2/2 |
| WASI via Rust | 15/15 | 12/15 | 15/15 | 2/2 |
| Wasm via Rust | 15/15 | 12/15 | 15/15 | 2/2 |
| Direct Wasm | 15/15 | 12/15 | 15/15 | 2/2 |

1. Changing 49 to 48 fails at line 8, column 5 with `expected [48], actual [49]`.
2. Reversing the expected pair gives `expected [1, 2], actual [2, 1]`. The sum would hide the error.
3. Changing the last expected value to `1 0 /` reports an error in the expected expression. Reaching this last failure also verifies continuation after the first two.
4. Add `test: rejected T{ drop -> trap }T ;` or `: broken ( -- ) drop ;` separately. Both fail checking. A previously compiled suite must never run after either edit.

The terminal and browser each kept 42 and the original cell value 7 after a successful write, a mismatch and a rejected assertion. Both recovered without printing the temporary letter A. A new console suite executes only its own cases even if the editor loaded an earlier failing one. With the network disabled, the single-file playground at 390 and 1280 pixels ran a passing pair, diagnosed a mismatch and incremented the retained 42 to 43.

## Reproduce

Use the [tool and runner setup](../development.md#run-knotforth-tests). Run from the repository root.

```sh
cargo fmt --all --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --locked
python3 tests/hosts.py
python3 tests/browser.py
```

Local Linux x86-64 verification used Rust 1.100.1, Node 24.22.3, Wasmtime 36.0.6 and Chromium 156.0.8078.79. The Rust workspace passed 354 tests, including documentation tests. The ordinary host suite checked 182 browser runs across 70 programs, 20 rejected sources and one interactive-only case. The focused five-runner check also ran separately with the two static controls. Browser checks covered desktop, emulated touch and offline use. Seven benchmark controls and six installer tests passed.

## Limits

This is a conformance check for the listed cases. It does not establish equivalence on every program. The existing comparison still classifies nine resource-boundary observations separately across the two Wasm routes. Tests compare integer stacks and expected runtime failure, without requiring identical backend trap messages. Output, heap state and UI effects are discarded. Compiled runs pay process startup per expression. An external timeout fails the runner, whereas the guest’s own instruction budget can be tested with `trap`. No performance claim or model evaluation follows from these counts.
