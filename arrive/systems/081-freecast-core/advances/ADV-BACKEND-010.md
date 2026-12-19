---
advance:
  id: "ADV-BACKEND-010"
  title: "Publish bounded UTF-8 output from direct exports"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: 2026-12-19T15:21:05Z
  review_time_estimate_minutes: 80
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 42
  risk_flags: []
  evidence: [tidy:preparatory, tdd:red-green, tests:integration, tests:e2e, docs:updated]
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-6e-output) · Follows [ADV-BACKEND-009](ADV-BACKEND-009.md)

Implement the compiled browser output interface for nested words, silent calls and failures.

## Behavioral Change

A host reads one completed call's text through the existing getters and still receives its signed integer or void result.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Pin the exact bytes of `examples/format.kf` and add success, trap and silent calls on a single instance in `tests/hosts.py`.
- [x] Reserve a bounded output area. Encode scalars, spaces, newlines and signed integers. Publish pointer and length only after success and clear them on entry.

## Bug Fixes

This adds output to the supported direct subset. The previous compiler rejected output operations. The existing browser ABI and the source language are unchanged.

## Risk + Rollback

A stale pointer can expose partial text after a trap. Reject output operations until publication is atomic if the recovery case fails.

## Evidence

- [x] Check that `report()` returns 7 and writes exactly `"A   B\nAB\n7 \n"`. Verify the 8 KiB boundary and a multibyte scalar.
- [x] Run `fail(0)` from `tests/fixtures/output-trap.kf` and check both getters are zero. Retry successfully and verify silent modules omit the getters.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

The [kforth workflow](../../../../.github/workflows/kforth.yml) checks the compiler and hosts. Local checks at `d9d1e31` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (209 tests), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (2 controls), `python3 tests/hosts.py` (191 checks) and `python3 tests/browser.py` (100 checks). Chromium 156 ran 39 pairs of results and output text per Wasm route across the three output programs. These are local results.

In Node 24, both routes matched `TextEncoder` for all 1,112,064 Unicode scalars and trapped on all 2,048 surrogate values plus five out-of-range integers. Each route also passed 10,065 signed decimal probes and 160 byte-limit cases. After warmup, 1,000 cycles of `fail(2)`, `fail(0)` and `fail(4)` returned 4, trapped with zero getters and returned 2, with no further memory growth. The 23 earlier direct host fixtures kept identical module bytes.

## Changes Made

- Extracted shared output detection, the [byte limit](../../../../src/runtime/output.rs) and reusable Wasm function declarations in `bea2e54`. All 208 prior tests passed. At `ba0378a` the two [direct tests](../../../../tests/direct.rs) failed on `Emit` in `gap` and `Cr` in `private`. All three direct tests passed at `d9d1e31`, including the build with Cargo absent from the child process path.
- [Direct wrappers](../../../../src/backend/direct.rs) give each host call a fresh count and publish only after return. Nested calls and execution tokens use the internal bodies. The [helpers](../../../../src/backend/direct/output.rs) write into the fixed 8 KiB range starting at byte one. Output-free modules omit memory and both getters. The ABI protects the published range. It does not erase raw memory on failure.
- The [host cases](../../../../tests/hosts.py) checked `report()` returning 7 with `"A   B\nAB\n7 \n"`, memory growth, independent instances and the first call after a trap. The [output fixture](../../../../tests/fixtures/output.kf) fills the buffer with 2,048 four-byte scalars or 8,180 spaces followed by `"-2147483648 "`. Adding one byte traps. The getter pair stays zero through a silent call.
- Three isolated compiler changes exposed different failures. See the [CFUNotes](../../../evidence/ADV-BACKEND-010.json). The REPL trace, both Node exercises on each route and all four practice cases with incorrect controls in [lesson 74](../../../../docs/learning/phase-16.md#74--when-does-output-become-visible) ran against the release CLI.

## Check for Understanding

1. Trace `7 dup . cr`. What remains on the data stack and which three bytes appear at the end of `report()`?
2. Walk from the public wrapper in `src/backend/direct.rs` through the two calls to `gap` in `examples/format.kf`. Why does calling `gap` from the host start a fresh buffer while `report` keeps both lines?
3. Call `letter()` and then `pair(-1,128578)` in `tests/fixtures/output.kf`. What could a host see if `start` forgot to clear `PUBLISHED`? Would a strict decoder accept it?
4. Which three bytes of the smiley can fit after 8,189 spaces? After this trap, how do `quiet()` and `letter()` expose a missing reset of `WRITTEN`?
5. Why does the decimal helper use unsigned division after negating a negative number? Find the single signed input for which the magnitude still has its high bit set.
6. In `tests/direct.rs`, why do a private `cr` and an unused template containing `emit` give different memory and getter exports? Predict the result after `make` creates an uncalled word from the template.
