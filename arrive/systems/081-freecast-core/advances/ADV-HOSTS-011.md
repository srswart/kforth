---
advance:
  id: "ADV-HOSTS-011"
  title: "Verify direct Wasm against the portable language contract"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "backend", "web", "checker"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: 2026-12-20T05:57:54Z
  review_time_estimate_minutes: 126
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 73
  risk_flags: []
  evidence: [tests:unit, tests:integration, tests:e2e, automation:controls, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [quality]
  work_products: [test_automation]
  practices:
    automation_control_validation:
      status: applied
  status: complete
---

## Objective

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract) · Follows [ADV-BACKEND-010](ADV-BACKEND-010.md), [ADV-BINDINGS-004](ADV-BINDINGS-004.md), [ADV-BACKEND-015](ADV-BACKEND-015.md)

Make every portable compiled browser case exercise both routes and inventory every exclusion by host capability.

## Behavioral Change

A contributor can see which exports, errors, outputs and state transitions agree and which interfaces belong to an interactive host.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Expand `tests/hosts.py` and `tests/browser.py` beyond integer examples. Inventory checked operations, declarations, imports and generated origins against positive and negative fixtures.
- [x] Compare every portable case with independent expectations on both targets. Keep native, WASI and interactive checks. Fail on an uncovered case, silent fallback or stale artifact.

## Bug Fixes

The old opt-in list happened to cover all 58 existing programs but let a new one miss the direct target. It missed a public void call and ten builtin operations had no checked witness. The corrected inventory also checks actual spellings for `true` and `false`. This change affects tests and teaching materials only.

## Automation Design and Oracle

Use three sources of independent answers in the [host suite](../../../../tests/hosts.py). Every portable program runs on native, WASI and both browser routes. Check the actual exported functions, empty imports, arity, output getters, exact UTF-8 bytes and expected traps. Run ordered calls twice with fresh instances. Preserve a separate instance for isolation checks. Compare completed pairs to the planned runs.

## Test Data and Environment

The [inventory](../../../../tests/inventory.json) assigns libraries, interactive programs and rejections. All remaining example and fixture files must have a runnable case. The [checker test](../../../../src/checker/coverage.rs) checks operations, declarations, origins, builtins and bindings. The new vocabulary and UI examples are handwritten local kforth. See the [coverage report](../../../../docs/evaluations/phase-16.md) for versions and the nine work-limit differences.

## Control Validation

The three controls identified `result expected 4, got 5`, `stale output pointer` and a missing `output-trap.kf` direct run. Each uses isolated state or a disposable set. A separate probe returned a valid stale module from a prior build and another supplied the Rust artifact to the direct runner. Both failed the path checks. Switching the Rust build into the direct environment failed to start Cargo.

## Stability and Operations

Each browser build starts in a fresh directory with a 120-second build and 45-second browser timeout. Source, route, call, arguments and first difference identify the failing step. A WebAssembly runtime exception can satisfy a trap expectation only inside the export call. The [interactive suite](../../../../tests/browser.py) verifies output rollback, capability handling, stack preservation and source diagnostics.

## Risk + Rollback

An omission can hide a regression. Keep the [checked vocabulary](../../../../src/checker/coverage.rs), inventory and runner together. To roll back, revert this advance and run the previous host and interactive suites at `03d8fdd`. No production compiler behavior changes.

## Evidence

- [x] The [coverage table](../../../../docs/evaluations/phase-16.md) accounts for 87 files and 160 compiled runs, including four library graphs, seven bindings, 247 user exports, helper getters, traps, state and repeated calls.
- [x] All three controls failed for the intended reasons. The [UI fixture](../../../../tests/fixtures/interactive.kf) passed checking, failed both builds and ran in the enabled browser.

## CI Evidence Notes

Local checks through `9ea070e` used the commands in the [workflow](../../../../.github/workflows/kforth.yml). Formatting and Clippy with warnings denied passed. `cargo test --workspace --locked` passed 216 tests. The locked release build and two Node performance controls passed. `timeout 490 python3 -u tests/browser.py` passed 110 checks. `timeout 780 python3 -u tests/hosts.py` passed 309 checks with a clean exit after the summary fix. No remote CI run exists for this local advance.

## Changes Made

Review the work in four parts. The combined score is red because the full matrix, checked inventory and teaching evidence span multiple files. They belong to one acceptance decision. Each part has a separate commit for review.

1. `691059a` extracted the original cases without changing membership.
2. `ed9f8f3` introduced the checked inventory and separating examples.
3. `04950ea` added comparison controls, fresh builds and interactive coverage. The first two processes reached all 308 individual checks, then failed printing the total because the duplicate-word probe had overwritten the rejection map with a path. `0b1c4a9` separated the variables.
4. `9ea070e` published [Lesson 81](../../../../docs/learning/phase-16.md#81--can-two-compilers-agree-and-still-be-wrong), the report and four verified exercises. See the [five CFUNotes](../../../evidence/ADV-HOSTS-011.json).

## Check for Understanding

1. Trace `true 2* false +`. If the words become `-1` and `0`, what will a check of lowered operations miss? Which span does `portable_vocabulary` inspect?
2. How can `total` in `direct-depth.kf` still return 12 if JavaScript loses the public `forward` wrapper? Which check distinguishes those cases?
3. A build fails and leaves a valid Wasm file on disk. How does `check_host` distinguish a new direct artifact from the old file or a Rust fallback?
4. Which stage accepts `interactive.kf`, which stages reject it, and why can two connections inside one Chromium tab produce different results?
5. Why does `bad-private.kf` report two line numbers for the same token? How would accepting any error containing “private” weaken the test?
6. Given the two versions of `attempt` in Lesson 81, predict the saved cell after inputs 2 and 0. Why must the harness copy output before asking for `current()`?
