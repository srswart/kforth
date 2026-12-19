---
advance:
  id: "ADV-BACKEND-008"
  title: "Preserve both stacks across loops and nested calls"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "runtime", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: 2026-12-19T14:48:33Z
  review_time_estimate_minutes: 70
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 34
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-6d-loops) · Follows [ADV-BACKEND-007](ADV-BACKEND-007.md)

Translate both structured loop forms and compute logical `depth` across word boundaries.

## Behavioral Change

Loop counters, accumulators and the caller's untouched stack prefix survive each iteration and call.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Trace `examples/loops.kf` and a `BEGIN … UNTIL` case with two values exchanged at a back edge. Add a nested helper that reports depth.
- [x] Lower loop headers, exits and simultaneous local transfers in `src/backend/direct.rs`. Pass prefix depth privately while preserving public signatures.

## Bug Fixes

The advance extends the supported integer subset. It leaves the checker, interpreter and Rust code generator unchanged.

## Risk + Rollback

A sequential assignment can overwrite a live operand. Disable direct loop emission if a back edge changes either stack.

## Evidence

- [x] Compare `sum-to` on −1, 0 and 4 for 0, 0 and 10. Check a one-iteration `UNTIL` and an inner call with an extra data item below its input.
- [x] Keep checker rejection of a leaking return-stack item. Verify `depth` excludes saved return values.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

The [kforth workflow](../../../../.github/workflows/kforth.yml) checks the compiler and hosts. Local checks at `cab86cc` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (207 tests), `node tests/perf/perf.test.mjs` (2 controls), `python3 tests/hosts.py` (170 checks) and `python3 tests/browser.py` (98 checks). The browser ran Chromium 156. These are local results.

The release CLI built the loop example, both new fixtures and arithmetic practice probes on both Wasm targets. In Node 24, 2,163 checks per route matched independent expectations. These included 2,000 exchanges over ordered pairs from −2147483648, −999, −7, −1, 0, 1, 2, 7, 999 and 2147483647 at counts −1, 0, 1, 2, 3, 4, 5, 16, 31 and 40. Large sums through 100,000 exercised signed wrapping. All eight previously supported host fixtures retained identical direct module bytes.

## Changes Made

- Extracted shared function declarations in `20c50a1`. The original direct integration test and artifact comparisons passed. New [tests](../../../../tests/direct.rs) in `4707ab9` failed on `Begin` in `sum-to`. After `ed6dc84` they advanced to the unsupported `Depth` in `level`. The full direct test passed at `cab86cc` with Cargo absent from the child process path.
- [Direct Wasm emission](../../../../src/backend/direct.rs) branches out with the post-test stack state or repeats with all changing values staged on the Wasm operand stack. The [loop cases](../../../../tests/fixtures/direct-loops.kf) exercise a swap, transfers between stacks, a negative exit flag, nesting, an immediate exit and a conditional loop. A mismatched return stack still fails at `REPEAT`.
- [Depth probes](../../../../tests/fixtures/direct-depth.kf) returned 0 for `level`, 1 for `measure-depth`, 3 for `outside`, 6 for `probe-loop(3)` and 12 for `total` on both compiled browser routes. Public wrappers start with an empty caller prefix. The host checks now verify the declared argument count as well as each result.
- Three faulty builds in isolated copies exposed gaps in simpler probes. See the [CFUNotes](../../../evidence/ADV-BACKEND-008.json). The two REPL exercises, Node comparison and four public prompts in [lesson 72](../../../../docs/learning/phase-16.md#72--what-survives-one-more-iteration) were checked against the release CLI, including the broken countdown and an incorrect sum.

## Check for Understanding

1. Immediately after the first `1-` in `4 sum-to`, what do the data and return stacks contain? What must the next iteration read?
2. Follow `Body::loop_block` in `src/checker/mod.rs` through `Op::LoopTest` in `src/backend/direct.rs`. Why does `exit-values` return 14 even though the body never runs?
3. Trace `3 7 2 flip-n` in `tests/fixtures/direct-loops.kf`. Why can a sequential assignment pass the one-trip case and corrupt the second trip?
4. Which values contribute to `depth` when `measure-depth` runs through `outside`? Where must `lower` keep the caller's contribution when the first temporary is written?
5. Why could a JavaScript client receive the right integer even if a private parameter leaked into the public signature? How does `tests/hosts.py` detect this?
6. In `tests/fixtures/direct-depth.kf`, why does `probe-loop(3)` contribute 9 to `total` but return 6 alone? Predict its contribution with two data values below its argument.
