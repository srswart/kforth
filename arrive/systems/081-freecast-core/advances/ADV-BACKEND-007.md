---
advance:
  id: "ADV-BACKEND-007"
  title: "Lower checked conditionals to direct Wasm"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: in_progress
---

## Objective

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-6c-conditionals) · Follows [ADV-BACKEND-005](ADV-BACKEND-005.md)

Compile integer `IF … ELSE … THEN` with the checker's existing branch joins and source locations.

## Behavioral Change

An export can guard a division. Only the selected arm runs, and any nonzero flag selects the true arm.

## Planned Implementation Tasks

- [ ] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Start with `examples/guard.kf` and `tests/fixtures/branch-trap.kf` in `tests/direct.rs`. Keep the failing `bad-join.kf` checker case.
- [ ] Extend `src/backend/direct.rs` to lower nested blocks, a missing else arm and joined values into valid MVP locals. Validate before publication.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Evaluating both arms could trap on a safe call. Restore the explicit unsupported-conditional error if either arm runs eagerly.

## Evidence

- [ ] Check separate `share` calls with 0, 4 and −5 for 0, 25 and −20 on both Wasm targets.
- [ ] Require `trap-if(0)` to return 42 and `trap-if(2)` to trap. A mismatched loan must fail before emission.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What remains after `0 share 4 share + -5 share +` and which divisions actually run?
2. How does a checked branch reach `lower` in `src/backend/direct.rs` and where does its result become available?
3. Why would emitting both expressions followed by Wasm `select` break `trap-if(0)`?
4. How would you test an inner conditional that leaves a caller's return-stack entry untouched?
