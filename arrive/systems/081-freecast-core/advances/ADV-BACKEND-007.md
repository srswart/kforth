---
advance:
  id: "ADV-BACKEND-007"
  title: "Lower checked conditionals to direct Wasm"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: 2026-12-19T13:28:59Z
  review_time_estimate_minutes: 65
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 29
  risk_flags: []
  evidence: [tdd:red-green, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: The existing lower match and fresh join IDs already isolate the change. No preparatory refactor was needed.
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-6c-conditionals) · Follows [ADV-BACKEND-005](ADV-BACKEND-005.md)

Compile integer `IF … ELSE … THEN` with the checker's existing branch joins and source locations.

## Behavioral Change

An export can guard a division. Only the selected arm runs, and any nonzero flag selects the true arm.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Start with `examples/guard.kf` and `tests/fixtures/branch-trap.kf` in `tests/direct.rs`. Keep the failing `bad-join.kf` checker case.
- [x] Extend `src/backend/direct.rs` to lower nested blocks, a missing else arm and joined values into valid MVP locals. Validate before publication.

## Bug Fixes

This extends the supported subset. Existing ownership rules and Rust emission are unchanged.

## Risk + Rollback

Evaluating both arms could trap on a safe call. Restore the explicit unsupported-conditional error if either arm runs eagerly.

## Evidence

- [x] Check separate `share` calls with 0, 4 and −5 for 0, 25 and −20 on both Wasm targets.
- [x] Require `trap-if(0)` to return 42 and `trap-if(2)` to trap. A mismatched loan must fail before emission.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Locally at `417f79e`, `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (207 tests) and `node tests/perf/perf.test.mjs` (two controls) passed. The [workflow](../../../../.github/workflows/kforth.yml) also runs `python3 tests/hosts.py` (161 checks) and `python3 tests/browser.py` (96 checks). Both passed locally in Chromium 156. The implementation is on the working branch pending publication.

In Node 24, both Wasm routes passed 672 additional checks each. The inputs were −2147483648, −17, −1, 0, 1, 2, 7 and 2147483647. Each input exercised `share`, `paired`, `trap-if` and 32 nested tests of a duplicated flag with one increment at the center. All ordered pairs exercised `nested` and `unchanged`. All triples exercised `transfer` against signed wrapping subtraction in the selected order.

## Changes Made

- The test at `ff489e7` failed on the unsupported `If` in `share`. It passed after `417f79e` with no Cargo on the child process path. The existing instruction match and fresh result IDs already provided the required structure, so no preparatory refactor was needed.
- In [the emitter](../../../../src/backend/direct.rs), the condition opens an empty-result Wasm block. Each arm transfers the selected values into fresh locals before its closing delimiter. This covers the implicit empty false arm and the return stack. Unsupported operations still fail even in an unreachable arm.
- [Both compiled routes](../../../../tests/hosts.py) returned 0, 25, −20 and 33 for `share`. Reusing an instance of `trap-if` gave 42, a trap and 42. The checker rejected `bad-join.kf` for different live loans. A separate faulty build confirmed the [new fixture](../../../../tests/fixtures/direct-branches.kf) catches omitted true-arm writes.
- [Lesson 71](../../../../docs/learning/phase-16.md) and [four practice questions](../../../../docs/learning/checks.md#phase-16--conditional-wasm) ran against the release CLI. The incorrect `0>` solution for W29 returned 0 on −3. See the [experiment notes](../../../evidence/ADV-BACKEND-007.json).

## Check for Understanding

1. For `3 7 1 transfer` in `tests/fixtures/direct-branches.kf`, what is on each stack at `THEN`? Which subtraction runs for flag 0?
2. Follow a literal zero flag from `Body::conditional` into `lower` in `src/backend/direct.rs`. Why does a checked `IF` still reach the emitter?
3. Why would computing both arms and using Wasm `select` cause `trap-if(0)` to fail? Which instructions skip the division?
4. In `nested`, how do both inner paths preserve the 5 on the return stack? What changes if the outer condition is zero?
5. If the true arm never wrote its joined locals, why might every `share` probe pass? Which case in `tests/hosts.py` detects that omission?
