# Portable knotforth on Apple Silicon

The public command corpus passed on all four routes at implementation revision `9cea743`. Both native routes ran 71 command entry points. The ARM test adapter and both Wasm routes also exercised 604 calls per configuration against the existing export oracles. The two ARM configurations used zero and two worker permits. A separate native command check at `e6f808f` compared success and failure on both native routes at both permit settings. Each Wasm route ran the trace on two fresh Chromium instances. An export trace keeps its store between calls, so a later read can detect an earlier failure that published a partial write.

| Advance | Observation | Distinguishing control |
| --- | --- | --- |
| 007 · Records and collections | The record command returned 73 and the generic command returned 42. A shared projection preserved its source. Sequence pop and map removal moved nested strings into new owners. | Swapping equal-width field weights produced 37 where 73 was expected. `map-work` removes and reinserts a key, exercises replacement at capacity and reads back the saved cell after rejected growth. |
| 008 · Execution tokens and recipes | `direct-tokens` returned 17 and `recipe` returned 42. A checked indirect call forwarded the caller’s stack prefix. | Quoting `reverse` in both branches preserved the 73 command result. The other branch returned 73 where 37 was expected. Invalid token and splice sources failed in the checker. |
| 009 · Portable bindings | `direct-bindings` returned 255178 from an image and its independently modified clone. The checksum of `123456789` was −873187034. | Grayscale red was 149 at (128,127) and 29 at (127,128). A pixel beyond the image trapped. A later call read the earlier committed cell. |
| 010 · Contracts and laws | With seed 42 the good law had 256 draws, 132 discarded and 124 applicable. The repeated faulty suite reported the same five failures and clause and caller locations across the four targets. | A deliberately false guarantee suppressed a pending letter and cell write. The next call still read 7. With contracts off the call published the letter and the next read saw 3. |
| 011 · Workers and channels | The task command returned 500 and the channel command returned 221714. Both permit settings passed transfer, cancellation, deadlock, instruction-budget and live-ticket controls. | Two distinct pthreads ran the checked square word. The test forced 10 to complete first, then 20 first in a fresh process. Subtracting by submission order returned −300 both times. A failed worker’s contract site survived join, receive and receiver close. |
| 012 · Inventory | The checker classified 68 operation variants, 11 word origins, three declaration forms, 93 builtin spellings and seven bindings. The ARM trace observed all 84 runtime builtin spellings and seven portable bindings. | Removing `direct-records.kf` from the plan named the missing fixture. Twenty invalid sources retained their checker diagnostics. The UI fixture produced the terminal target’s browser-host diagnostic. |

The [word-by-word matrix](arm64-vocabulary.md) names a checked spelling, an executed call and its independent expected result. A separate instrumented executable recorded which instructions ran and had to satisfy the same oracles as the ordinary executable. Two frontend spellings, `param` and `splice`, expand before emission. Their generated words returned 43 in `staged.kf` and 42 in `quotation.kf`. The seven UI spellings require a browser session. Sequence and ordered-map methods are generated for each declared type and have their own operation and failure cases. [Checked inventory](../../src/checker/coverage.rs) · [Host cases and expected values](../../tests/hosts.py)

## Host policies and limits of the result

- Of the 604 export calls, 595 have the same expected observation on both Wasm routes. Nine expectations differ. Five exceed direct Wasm’s ordinary binding or text work meter and four read back state after such a call. ARM follows the Rust-backed native policy. For example, 64 image copies succeed in an ordinary native command, and a task-enabled invocation shares instruction, text and transfer budgets across its workers.
- A worker contract exposed a diagnostic difference between the existing native scheduler modes. The inline Rust-backed runner could report a clause and an outer call. A threaded failure in the same source reported a reason containing the clause byte. ARM carries both the clause and its nearest checked caller with the failed delivery. A failure at the worker entry identifies the spawn site in either mode.
- The ARM command requires a private `main ( -- i32 )`. The stateful export adapter and synchronized worker interposer are test hosts. The qualification ran locally on Apple Silicon, macOS 27.3, Apple SDK 27.3 and Chromium 159. Device coverage for the macOS 13 deployment floor, distribution and performance measurements belong to the delivery phase.
- The prior bowling scorer also passed its 129 body checks and all 11 exact status and payload frames after the runtime changes. The consumer checkout was `7d0f1fd`. The corpus includes the padded 1,719-byte request and the 1 MiB request. [Scorer corpus and verifier](../../tests/arm64_macos/scorer.py)

## Reproduce

From this checkout on Apple Silicon, use the Apple Command Line Tools, Python with Playwright and its Chromium browser, Node, and the Rust `wasm32-unknown-unknown` target. The compiler build packages the runtime. Compiling a knotforth application for ARM subsequently uses the local SDK and that archive.

```sh
cargo build --locked
python3 tests/arm64_macos/parity.py
python3 tests/arm64_macos/integer.py -v
python3 tests/arm64_macos/resources.py -v
python3 tests/arm64_macos/scorer.py ../083-wasm-test
cargo test --workspace --locked
cargo clippy --workspace --locked --all-targets -- -D warnings
```

Use `CHROMIUM=/path/to/chrome` to select an existing browser. Use `python3 tests/arm64_macos/parity.py --target arm64-macos-direct direct-records direct-tasks` for a short local run. The full gate compares the trace table with the tracked matrix. To regenerate it after an intentional vocabulary change, pass `--write-matrix docs/evaluations/arm64-vocabulary.md`. [Exercise](../learning/arm64-parity.md) · [Worked answers](../learning/arm64-parity-answers.md)


## Teaching and local evidence

The six advance records contain 24 refreshed questions. The [exercise](../learning/arm64-parity.md) passed both choices and its wrong-target variant failed on the false branch while the command still printed 73. Two new CFUNotes record experiments on the [worker failure boundary](../../arrive/evidence/ADV-ARM64-011.json) and the [executed vocabulary check](../../arrive/evidence/ADV-ARM64-012.json). Two earlier observations were reanchored. The other decisions are covered by the fixtures and worked answers.

The workspace tests, Clippy, ARRIVE plan check, strict artifact validation and resident check passed locally. ARRIVE skipped immutable attestations for these advances because this checkout has no `.arrive/arrive.lock`.
