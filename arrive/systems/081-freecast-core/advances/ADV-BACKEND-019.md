---
advance:
  id: "ADV-BACKEND-019"
  title: "Preserve contract checks and rollback in direct Wasm"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime"]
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

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-RUNTIME-011](ADV-RUNTIME-011.md).

Preserve contract checks across direct Wasm calls, typed dispatch and publication of state.

## Behavioral Change

Trigger a zero guarantee after writing output and a cell. A later call must observe no new text and the original value. Compare the reported clause with the interpreter.

## Planned Implementation Tasks

- [ ] Inspect `src/backend/direct.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Map private clause functions and failure sites without perturbing token indices. Place exit checks before the outer commit.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Publishing before checking leaks a failed result. Refuse direct contract builds until commit order is fixed.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which cell value survives a failing exit check?
2. Where should the direct wrapper publish the output length?
3. How could a shifted function index make a legal token call the wrong clause?
4. What new test covers a nested call with a successful inner guarantee and a failing outer one?
