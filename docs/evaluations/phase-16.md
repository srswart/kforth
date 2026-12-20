# Phase 16 · Portable Wasm coverage

[ADV-HOSTS-011](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-011.md) · [Lesson 81](../learning/phase-16.md#81--can-two-compilers-agree-and-still-be-wrong) · [Host runner](../../tests/hosts.py)

Both browser targets pass the specified traces for **59 programs and 247 distinct program exports**. Of 480 calls per pass, 471 have identical expectations. Five calls cross a work limit enforced by direct Wasm. Four subsequent reads observe the difference. All nine are listed below. No fixture or run is unaccounted for. The Rust route remains the default pending [ADV-HOSTS-012](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-012.md).

## Reproduce

Use the [host setup](../development.md#test-all-three-hosts) and the checked-in fixtures at `0b1c4a9`. The local Linux run used Rust and Cargo 1.100.1, both Wasm targets, the locked dependencies, Wasmtime 36.0.6, Playwright 1.62.0 and Chromium 156.0.8078.79. The CI workflow tracks stable Rust and uses Playwright's own Chromium. Record the printed versions when comparing runs.

```sh
cargo test --locked --lib portable_vocabulary -- --nocapture
python3 -u tests/hosts.py
python3 -u tests/browser.py
```

The suites build the release CLI. Each browser build starts in an empty directory. The direct process has an empty search path and an offline, empty Cargo home. Both the target path and the Wasm header must match. A previous successful build can leave a valid file after a later syntax error. Reading the newest file in a shared directory would give misleading evidence.

## What runs

Every row runs twice per route. Each pass starts a new instance, then reuses it for all calls in order. The six single-call cases run their call twice per pass. Counts below cover one pass on one route. The final two columns count expected Wasm traps.

| Source of expectations | Programs | Exports | Calls | Calls checking output | Rust traps | Direct traps |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Output and resource boundaries | 6 | 26 | 78 | 78 | 18 | 23 |
| Shared REPL examples plus extra compiled probes | 44 | 171 | 294 | 0 | 9 | 9 |
| Failures, state and recovery | 9 | 50 | 108 | 59 | 42 | 42 |
| **Total** | **59** | **247** | **480** | **137** | **69** | **74** |

That gives 1,920 checked invocations across the two targets and both passes. The count excludes inspection calls and fault injections. Every module must have zero imports. Match every public function name and arity, including void returns. Only linear memory and the two zero-argument output getters may accompany program exports. Check UTF-8 with fatal decoding, retaining the initial byte order mark. Check pointer zero for empty output, re-read after memory growth, and inspect a separate instance for isolation. A mismatch reports the source, target, first failing call and arguments.

The [inventory](../../tests/inventory.json) and the runner classify all 87 `.kf` files beneath `examples` and `tests/fixtures`.

| Role | Files | Evidence and boundary |
| --- | ---: | --- |
| Portable programs | 59 | Both compilations and native and WASI command results. The 44 shared examples also supply successful stack probes for the two REPLs. |
| Libraries | 5 | Four roots exercise `Grid`, the two diamond graphs via `double` and `triple` sharing `base`, and the nested `Tags` records. Libraries have no standalone entry point. |
| Invalid input | 20 | The checker must match a pinned location, token and reason. Both builds must fail with that diagnostic and leave no artifact. Both REPLs check their own presentation. Includes syntax, ownership, branches, loops, privacy, staging, types and workers. |
| Interactive definitions | 1 | [All seven UI words](../../tests/fixtures/interactive.kf) pass checking. Both targets reject the program during lowering. The browser engine needs the controls enabled to return 42. |
| Interactive scripts | 2 | `counter.kf` and `marker.kf` install handlers at the prompt. [Offline browser tests](../../tests/controls.py) exercise real clicks, touch, graphics and rollback. |

The [checked vocabulary test](../../src/checker/coverage.rs) assembles the same graphs. Exhaustive matches cover 57 operation variants, 3 declarations and 10 origins. It checks the spelling and operation of 81 portable builtins, the 7 controls separately and all 7 registered bindings. This covers checked forms, including template parameters, splices, compiler words, quotations, generic instances and library code. Compile-time forms need no public runtime export. The counts describe the fixtures. Other type combinations and control paths can still contain defects.

## Where the answers differ

Ordinary Rust-backed calls have no corresponding [image and checksum](../tech-direction/rust-bindings.md#direct-wasm-helpers) or [text](../tech-direction/storage.md#direct-wasm-strings) work meter. The direct limits are 16 MiB of image work and 4 MiB of text work. The routes receive the same arguments.

| Probe | Rust result | Direct result | Next `current()` in Rust / direct |
| --- | --- | --- | --- |
| `filters(64)` | 255 and A | trap, empty | 64 / 63 |
| `copies(64)` | 255 and A | trap, empty | 64 / 63 |
| `reads(131071)` | 32 and A | trap, empty | 131071 / 131070 |
| `grow(65537)` | 2097184 and A | trap, empty | 65537 / 65536 |
| `copy-size(43691)` | 1398112, empty | trap, empty | No cell write |

Each overrun follows a successful boundary call. A trap must discard both the tentative update and its output. The [channel tests](../../tests/fixtures/channel-work.kf) also read the saved cell after six kinds of failure and run a valid send again. Separate direct-only probes inspect scratch RGBA, arena growth, freed string descriptors and channel reuse. Native thread counts, WASI entry points, REPL command history and UI events belong to their respective hosts.

## How to challenge the test

Each run deliberately flips one result from 4 to 5, substitutes the preceding output pointer after division by zero and removes the direct `output-trap.kf` run from a copy of the expected set. The comparator must identify the wrong result, stale pointer and missing pair separately. Faults use disposable instances. Real coverage is credited only after successful runs. A test timeout, failed build or invalid module cannot satisfy an expected runtime trap.

For a new word, give a portable fixture an observable use and independent answers, or add a specific rejection with its capability boundary. Add the call to the shared, output or failure list. The file inventory, checker test, public export comparison and completed runs catch different kinds of omission.
