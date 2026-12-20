---
advance:
  id: "ADV-WEB-015"
  title: "Compile an in-memory project inside browser Wasm"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "backend", "checker", "packages"]
  started_at: "2026-12-19T13:08:22Z"
  implementation_completed_at: 2026-12-20T06:49:45Z
  review_time_estimate_minutes: 93
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 51
  risk_flags: []
  evidence: [tidy:preparatory, tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: applied
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 17](../../../../docs/roadmap.md#phase-17) · [Design reference](../../../../docs/tech-direction/repl-contract.md#browser-compiler) · Follows [ADV-HOSTS-012](ADV-HOSTS-012.md)

Expose a browser compiler that accepts root text and attached libraries and returns validated direct Wasm bytes or located diagnostics.

## Behavioral Change

`engine.compile(source, libraries)` accepts a snapshot supplied by the caller. It never executes the file or reads definitions from the running REPL.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Exercise `src/libraries.rs`, `kforth::check` and `backend::emit_wasm` from a filesystem-free adapter in `src/web/compiler.rs`. Specify input, artifact and diagnostic limits.
- [x] Return copied bytes, export signatures and source identities through `web/engine.js`. Keep session requests separate and test failures after a successful compile.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Reusing a mutable Wasm view could corrupt a previous artifact. Copy responses before another request and disable just the compile API on failure.

## Evidence

- [x] Compile `examples/math.kf` and the shared library project offline. Verify an independent instance returns 49 for `calculate(3,4)` and agrees with the CLI.
- [x] Accept a browser file with exports and no `main`. Reject a missing import, a bad loan and a file without exports. Preserve a live REPL stack and never return cached bytes with an error.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Local checks through `4729923` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (218 tests), `cargo build --release --locked` and `node tests/perf/perf.test.mjs` (7 checks). `python3 tests/hosts.py` logged 309 passes, including the 160 browser runs and the nine documented work-limit differences. `python3 tests/browser.py` logged 111 passes, including standalone HTML and offline compilation. `python3 tests/compiler_browser.py` passed again with the oversized module probe in `cf63458`. No remote CI run was requested.

## Changes Made

- `70f0029` retained header spans and extracted source lookup. All 216 existing Rust tests passed. At `2e2c81a`, Rust lacked `assemble_project` and Chromium reported `a.compile is not a function`. `fcfd374` corrected the library fixture.
- `b0eb46a` mapped diagnostics from dependency order to attachment indices and local UTF-8 byte ranges. `9adb8ea` added separate [compiler buffers](../../../../src/web/compiler.rs) and a [JavaScript API](../../../../web/engine.js) that copies the emitted module. The [contract](../../../../docs/tech-direction/repl-contract.md#browser-compiler) records the limits.
- `4729923` compared all 59 portable projects with CLI bytes in [offline Chromium](../../../../tests/compiler_browser.py). The math and shared-library exports returned 49 and 20. Both the console's 9 and an unfinished word survived. `cf63458` checked recovery after refusing a module larger than 1 MiB.
- `11c2dad` added [Lesson 83](../../../../docs/learning/phase-17.md) and four practice cases. Correct and faulty variants ran against the embedded engine. See [five CFUNotes](../../../evidence/ADV-WEB-015.json). [ADV-WEB-016](ADV-WEB-016.md) connects editor revisions to this synchronous API.

## Check for Understanding

1. Trace `calculate(3,4)` in `examples/math.kf` while the REPL holds 9 and an unfinished word. What can `engine.inspect()` see after compilation and after the call?
2. Why does `web/engine.js` copy the returned bytes? Predict what can happen to a saved view after a large image import in the same engine.
3. Why can a file without `main` compile for the browser even when a native build rejects it? Which word does the caller choose in Lesson 83?
4. In `tests/libraries.rs`, why does an error in Base belong to file 3 when Base is assembled first? How do you recover the token after an emoji?
5. How does `tests/compiler_browser.py` produce a long link diagnostic? Which location survives truncation and why should the editor keep it?
6. Two clients compile the same root, but one edits Double. Predict both values for `combined(4)`. Which limit in `src/web/compiler.rs` can still reject a valid project well below 64 KiB?
