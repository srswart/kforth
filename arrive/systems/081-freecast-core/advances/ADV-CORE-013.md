---
advance:
  id: "ADV-CORE-013"
  title: "Run one test file on five targets"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "runtime", "backend"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: planned
---

## Objective

[Phase 20A](../../../../docs/roadmap.md#phase-20a) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-a)

Depends on [ADV-BACKEND-016](ADV-BACKEND-016.md), [ADV-BACKEND-017](ADV-BACKEND-017.md).

Add `kforth test file.kf` and explicit native, wasi, wasm and wasm-direct targets.

## Behavioral Change

Run a file without `main`. A mismatch exits unsuccessfully with the file, assertion span, expected and actual stacks. Unsupported targets and missing runners produce different errors.

## Planned Implementation Tasks

- [ ] Inspect `src/driver/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Use the interpreter by default. Dispatch compiled tests to isolated harnesses, prevent stale artifact reuse and document tool requirements and exit behavior.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A missing runner could appear as a passing suite. Withdraw the failing target and preserve the other explicit choices.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which path runs with no target argument?
2. How does the driver know which source span owns the second failing case?
3. Why would retrying a missing direct runner through Rust weaken the result?
4. How should a caller distinguish no tests discovered from a clean run?
