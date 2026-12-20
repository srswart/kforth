# Phase 17 · Offline compiler verification

All four workflows produced the same 784-byte Wasm file. Each file matched a separate `kforth build --target wasm-direct` build of the edited root and library. A fresh offline browser context instantiated each download with zero imports. The five negative controls each triggered their intended check.

## Reproduce

With the [browser dependencies](../development.md#test-all-three-hosts) installed, run `python3 tests/browser.py --compiler-offline`. The [full suite](../../tests/browser.py) includes the same [workflow](../../tests/compiler_offline.py). This run used revision `2c03a36` and Chromium 156.0.8078.79 on Linux.

| Distribution | Viewport in CSS pixels | Input | Startup requests | Offline network attempts | Worker launches |
| --- | --- | --- | ---: | ---: | ---: |
| Local static site | 1280 × 820 | Keyboard | 13 | 0 | 6 |
| Local static site | 320 × 640 | Emulated touch | 13 | 0 | 6 |
| Single HTML | 1280 × 820 | Keyboard | 0 | 0 | 6 |
| Single HTML | 320 × 640 | Emulated touch | 0 | 0 | 6 |

The counts describe this run. Every case starts in a new context with service workers blocked. Request interception disables the HTTP cache. Only the local server can supply the hosted page during startup. The test blocks network access after load and **Wasm ready**. It supplies the standalone HTML to a blank page with networking disabled from the start. Worker scripts can appear as local requests. A matching worker URL must identify each such request.

## What passed

- A long invalid library header forced the diagnostic to scroll. The location link selected exactly the bad token in `calc.kf`. Repairing it, compiling and editing the library retired the previous download.
- The desktop path used Tab, Shift+Tab, Enter, arrow keys and the compile shortcut. The touch path checked control centers and tapped buttons. The size checks require at least 32 × 32 CSS pixels for Compile and build controls and 24 × 24 for the other targets exercised.
- `diff(-17, 5)` returned −22 and printed `"-22 \n"`. During `spin` the console advanced from 9 to 10. Stop closed the worker. `report()` then returned 7 with `"A   B\nAB\n7 \n"` and left the console unchanged. After Reset build, `triple` produced 30. Run started a new session and left 7 with the same report text.
- Each saved `main.wasm` had SHA-256 `236ba0cc50caee3a4f7696406dbb1237f9a2b3f137fe5c9ed18e97ebc702575b`. The suite compares bytes to a fresh CLI build each time. The digest identifies this run.

## What the controls caught

| Deliberate fault | Detection |
| --- | --- |
| Catch a denied fetch for `unexpected.kf` on each distribution | Both request logs contain the attempted URL even though the page swallowed the failure. |
| Hide Compile | The touch check rejects the missing action before attempting a tap. |
| Remove Compile from the tab order | The keyboard check cannot reach the still-visible button. |
| Supply the first successful worker result under the next request's ID | The saved module still runs and is 784 bytes long. Its `diff(-17, 5)` returns −12. The byte comparison rejects it. |

Each run creates a folder under `target/compiler-offline/`. Its JSON files record the browser, viewport, step, requests, workers, errors, observed stack values, calls and download details as applicable. On the first unexpected failure the test captures a screenshot if the page is still available. Closing the context discards the profile. The test deletes temporary downloads after reading them.

## Scope

The hosted check covers continued operation after disconnection. A fresh hosted visit still needs the server. The single-file check covers the embedded document. Local file permissions, download handling, native pickers and virtual keyboards vary by device. Playwright supplied file contents and touch-mode select values. No physical handset or browser other than Chromium was tested.

[Lesson 87](../learning/phase-17.md#87--can-a-working-download-be-wrong) gives the manual steps and the two input pairs that distinguish a useful check from a misleading one.
