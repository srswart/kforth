# Offline goal verification

On Linux, two clean searches over [goal.kf](../../examples/goal.kf) found `>r max r> min` at attempt 6 in round 1. Each started with an empty directory, an isolated home, an empty `PATH`, no provider settings and no previous solution. [Run the example](../development.md#solve-a-goal-offline) or run `python3 tests/hosts.py` for the automated controls. The sample asks for a number clamped to ordered bounds. For input 99 with bounds 0 and 10, the body sets 10 aside, takes the maximum of 99 and 0, restores 10 and takes the minimum.

## Repeatability

| Observation | Trial 1 | Trial 2 |
| --- | --- | --- |
| Accepted body | `>r max r> min` | `>r max r> min` |
| Proposals / rounds / HTTP calls | 6 / 1 / 0 | 6 / 1 / 0 |
| Shown / laws / withheld | 2 / 1 / 1 | 2 / 1 / 1 |
| Law draws / discarded / applicable | 256 / 132 / 124 | 256 / 132 / 124 |

The [host test](../../tests/hosts.py) removes the provenance timestamp before comparing entries. Seed 42 selects the second assertion by a partial Fisher–Yates shuffle of example indices. Law generation starts separately with seed 42. These values refer to policy `gate-1 split-1 laws-1`.

| SHA-256 input | Digest |
| --- | --- |
| Original file | `b3f35c220e26bc41d518156ae63f236be1966d7db48a17a448eae90836a88e09` |
| Canonical specification | `269e9e8ee889cdd0524bd0ddf4cc1062e6c994fa7091da123e108bbe1b5aa43c` |
| Vocabulary | `742280585869263299449609ea2df4b5c7a4fd9491e1c2cda81df952d93feaa3` |
| Body | `6ab95ad9349cf722b26c3979c4c804b0c576190d9026712e9952c54286c7847a` |

## Independent checks

The oracle rejected a fabricated `drop drop` solution with plausible counts first. After solving, the harness appended three calls to `clamp` and computed the expected answers with Python’s `min(10, max(0, n))`. These exercise the wrapper independently of the goal assertions. They reuse the same three input values, so this check measures agreement and integration. It cannot measure generalization to unseen inputs.

| Runner | Three examples + one law + three additional calls | Results for 5, −3, 99 | Saved bytes |
| --- | --- | --- | --- |
| Interpreter | 7 passed | 5, 0, 10 | Unchanged |
| Native | 7 passed | 5, 0, 10 | Unchanged |
| WASI | 7 passed | 5, 0, 10 | Unchanged |
| Rust Wasm | 7 passed | 5, 0, 10 | Unchanged |
| Direct Wasm | 7 passed | 5, 0, 10 | Unchanged |

## Failure controls

- Edits to an expectation or linked law reopened the goal. Changing a helper with the same effect also failed revalidation. A changed body with the old digest failed decoding. A hidden output operation failed before search. See [project tests](../../tests/projects.rs).
- [Solver tests](../../src/synth/tests.rs) injected failures at all seven stages. A divergent direct result blocked acceptance. A repeated CRC over 56,000 bytes exhausted four million direct fuel units and left the lock intact. The in-process Wasm verifier also limits module bytes to 4 MiB and guest memory to 64 MiB. Direct comparison covers example observations. Generated law draws run in the interpreter during acceptance.
- The privacy control checked eight requests for two distinct hidden integers. The repair received only the Withheld stage for that failure. For a public loan error the checker located the borrow at byte 0 and the failed drop at byte 7.
- Enumeration matched a reference walk over 1,093 sequences of `>r`, `r>` and `drop` through length six. An additional `String` regression exercised the overloaded `len`. The full search is bounded and incomplete.
- Cancellation, a changed source and a superseded lock prevented publication. The terminal preserved its earlier token and stack after exhaustion. Linux `strace -f -e trace=network` observed zero network calls during a release solve. This measurement covers that run only.

## Verification and limits

The verification environment used x86-64 Linux, rustc 1.100.1, Node 24.22.3, Wasmtime 36.0.6 and Chromium 156.0.8078.79. The base was `1306c89`. The final implementation tested was `82ddc99`.

- Formatting, strict workspace Clippy, `cargo test --workspace --locked --no-fail-fast -j 3` (385 tests), WASI library check and release builds passed. The installer passed six tests and the performance harness passed seven controls.
- The full host suite passed 182 browser runs across 70 programs, 20 rejection cases and one UI exclusion. Nine existing binding and text budget differences were classified separately. After the final checker and enumeration fixes the five goal routes were run again with identical evidence.
- `python3 tests/browser.py` passed. The touch worker test solved, exported, ran, tested, compiled, cancelled, discarded a late reply and rejected a stale import. The distributed offline page also passed Solve, Run and Test at 320 and 1280 pixels. The Wasm payload increased from 1,763,436 to 3,540,979 bytes across the phase, including the embedded wasmi verifier.
- The Zed extension passed four tests and built for `wasm32-wasip2`. Four grammar cases and 34 example and library files parsed locally. The [LSP test](../../tests/lsp.rs) checked source and lock revisions over stdio. Live Zed file association, Windows replacement and power-loss durability remain unverified. See the [Zed walkthrough](../tech-direction/zed.md#inspect-a-goal).
- The [thirteen lessons](../learning/phase-20c.md) and [four practice prompts](../learning/checks.md#phase-20c--goal-words) use these same controls. No model or remote provider participated. The [later evaluation protocol](../tech-direction/synthesis-evaluation.md) remains separate.
