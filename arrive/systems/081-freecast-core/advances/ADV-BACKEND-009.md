---
advance:
  id: "ADV-BACKEND-009"
  title: "Link generated words, modules and typed execution tokens"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "syntax", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: 2026-12-19T15:01:45Z
  review_time_estimate_minutes: 98
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 49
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-8-execution-tokens) · Follows [ADV-BACKEND-008](ADV-BACKEND-008.md)

Resolve callable checked bodies across imports, compile-time expansion and concrete integer specializations.

## Behavioral Change

A generated word can be quoted and called by its existing stack effect. Private helpers remain private.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Use `examples/dispatch.kf`, `examples/metaprogramming.kf` and two modules with equal local names. Inspect concrete calls in `compiled_words()`.
- [x] Build a stable function map for bodies, declarations and private helpers. Dispatch only to compatible quoted targets and forward logical depth.

## Bug Fixes

This extends the direct integer subset. The previous compiler rejected the declarations before attempting to link them. The checker and source language are unchanged.

## Risk + Rollback

Skipping an entry can redirect every subsequent call. Restore rejection of the affected origins and token operations together.

## Evidence

- [x] Verify `dispatch(1) = 43`, `dispatch(0) = 3` and `calculate(1) = 42` in the staged example. Compare the public export set.
- [x] Reject forged integer tokens and incompatible effects in the checker. Confirm uncalled templates introduce no callable exports.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

The [kforth workflow](../../../../.github/workflows/kforth.yml) checks the compiler and hosts. Local checks at `71ee484` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (208 tests), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (2 controls), `python3 tests/hosts.py` (188 checks) and `python3 tests/browser.py` (100 checks). The browser ran Chromium 156. These are local results.

The release CLI built the twelve new [direct host cases](../../../../tests/hosts.py) and a small template followed by `inc`, `dec` and `routed` on both Wasm targets. In Node all 13 programs per target had zero imports, the expected public function names and 3,367 correct answers per target. Inputs included both signed integer limits, all 288 grid positions, 1,728 ordered triples for `select-pair` and loop counts 0–39. The eleven previously supported cases retained identical direct Wasm bytes.

## Changes Made

- Extracted `quoted_targets` in [the Rust backend](../../../../src/backend/mod.rs) in `4b0a528`. All 207 existing tests passed. Both [direct tests](../../../../tests/direct.rs) failed at `b13af3a` on the declarations `adder` and `unused`. Both passed after `71ee484`, including direct compilation with Cargo absent from the child process path.
- [The direct compiler](../../../../src/backend/direct.rs) assigns private function indices to runtime bodies before emitting calls. It skips compile-only entries, links concrete instances even when their callers come first and preserves public arity. The [module case](../../../../tests/fixtures/direct-link.kf) selected 3 or 7 through independently specialized private words with the same short name.
- Both routes returned 43 and 3 for `dispatch(1)` and `dispatch(0)`, and 42 for `calculate(1)`. The [token cases](../../../../tests/fixtures/direct-tokens.kf) cover nested depth, empty input and result lists, loops and the return stack. The checker rejects integer tokens, incompatible effects and private imports. The direct compiler still rejects unsupported generated runtime bodies.
- Three isolated compiler changes exposed silent miscompilations. See the [CFUNotes](../../../evidence/ADV-BACKEND-009.json). The REPL trace, both Node examples, both rejected files and all four practice cases with incorrect controls in [lesson 73](../../../../docs/learning/phase-16.md#73--which-word-does-execute-call) ran against the release CLI. The review score flags `auth` for token terminology. The tokens here select kforth words and carry no credentials.

## Check for Understanding

1. Trace `0 dispatch` in `examples/dispatch.kf`. What integer and token reach `execute`? What changes if the flag is −7?
2. Walk from `Op::Quote` in `src/checker/mod.rs` to `lower` in `src/backend/direct.rs`. Why can both branches share a checked effect while each needs its own runtime value? Which flag catches the mistake of using the effect as the value?
3. Place a template before `inc`, `dec` and a public word calling `inc`. Which function will `call` reach if it emits the raw checked ID? Why can Wasm validation accept that call? How does the first pass repair it?
4. In `tests/fixtures/direct-tokens.kf`, why does `nested(10)` return 12 when `choose(10,0)` returns 11? Which call needs to include the saved 8 in the logical depth?
5. Trace `3 7 0 select-pair` in `tests/fixtures/direct-link.kf`. How do the two private `pick-one` specializations stay distinct? What would change if the right module used `drop` instead of `nip`?
6. In the structural test in `tests/direct.rs`, why does the body of `route` contain one call even though it quotes three times? Predict the call set if it also quotes and drops `decoy`.
