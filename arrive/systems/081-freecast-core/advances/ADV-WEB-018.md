---
advance:
  id: "ADV-WEB-018"
  title: "Run typed exports and download the current module"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "backend", "hosts"]
  started_at: "2026-12-19T13:08:22Z"
  implementation_completed_at: 2026-12-20T09:11:49Z
  review_time_estimate_minutes: 81
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 43
  risk_flags: []
  evidence: ["tidy:preparatory", "tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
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

[Phase 17](../../../../docs/roadmap.md#phase-17) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-6e-output) · Follows [ADV-WEB-016](ADV-WEB-016.md), [ADV-WEB-017](ADV-WEB-017.md)

Make compiled programs usable both in the playground and in a separate Wasm host.

## Behavioral Change

Choose a public word, supply signed integer arguments, inspect text and result separately, then save the exact validated module.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Derive argument controls from checked signatures. Validate arity and the full signed range before calling the worker. Distinguish zero, void and a trap.
- [x] Decode output bytes with a fresh view. Bind the download to the successful revision, revoke replaced URLs and document a minimal external invocation.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Coercing a value in JavaScript can hide an invalid argument. Refuse malformed input and withdraw execution controls for stale builds.

## Evidence

- [x] Run `calculate(3,4)` for 49 and `report()` for text plus 7. Save bytes, instantiate outside the playground and compare export results.
- [x] Reject missing, fractional and out-of-range inputs. Check a void call, a zero result, a trap and a subsequent success without retained output.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Local checks through `eff06c0` passed `python3 tests/browser.py` (119 passes in Chromium 156, including 59 project comparisons through the worker and synchronous APIs), `node --check` on every web module, `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (218 tests), `cargo build --release --locked` and `node tests/perf/perf.test.mjs` (7 tests). Node ran the actual saved modules offline. Browser widths were emulated. No physical phone or hosted CI run was used.

## Changes Made

- `a647d82` separated the successful build and call rendering paths. All 117 existing browser checks passed. At `85c8bd1`, `python3 tests/compiler_exports.py` failed with `missing typed exports or Wasm download`. The same checks passed after `27c27c9`.
- The [editor caller](../../../../web/compiler.js) builds argument fields from public stack effects and rejects malformed inputs before starting a job. It reuses the [worker's post-call memory read](../../../../web/engine.js). `report()` returned 7 and printed 12 bytes. The browser distinguished a void result, 0, and a trap followed by a successful call.
- [Download checks](../../../../tests/compiler_exports.py) compared saved bytes to CLI builds and ran them in fresh offline contexts. `calculate(3, 4)` returned 49, then 1 after editing. `eff06c0` covered a library edit that changed `combined(4)` from 20 to 22, verified the root filename and kept signed limits readable at 320 and 360 pixels.
- `383907f` added the [caller contract](../../../../docs/tech-direction/repl-contract.md#arguments-and-downloads), [Lesson 86](../../../../docs/learning/phase-17.md#86--which-program-did-you-download) and four practice cases with counterexamples. See [five CFUNotes](../../../evidence/ADV-WEB-018.json). [ADV-HOSTS-013](ADV-HOSTS-013.md) covers the full offline and narrow-screen workflow.

## Check for Understanding

1. In `examples/numbers.kf`, trace `-17 5 signed-pair` and its reversal. Why would both Arithmetic builds in `tests/compiler_exports.py` miss reversed fields?
2. In `web/compiler.js`, which inputs would `Number` or `parseInt` incorrectly accept? How can the fields in `web/style.css` hide digits even when the page fits?
3. In `web/engine.js` and `web/compiler.js`, how do the result paths differ for `gap(0)`, a silent 0 and a trap after `emit`? Why read memory after the call?
4. If `+ square` and `- square` produce files of equal size, how does `tests/compiler_exports.py` prove the second download belongs to the edited source?
5. When `base.kf` is open, which file does `editor.fill` change and what should Download Wasm save? How would you isolate the next single-file test?
6. Trace two rapid downloads in `web/compiler.js`. What happens if the first timer always revokes the current URL? What should a library edit do before the second timer fires?
