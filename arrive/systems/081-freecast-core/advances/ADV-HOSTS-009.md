---
advance:
  id: "ADV-HOSTS-009"
  title: "Verify matched comparisons of model size and teaching material"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "core"]
  started_at: "2026-12-19T09:46:21.358928537+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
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
  facets: [quality]
  work_products: [test_automation]
  status: planned
---

## Objective

[Phase 14A](../../../../docs/roadmap.md#phase-14a) · Follows [ADV-HOSTS-006](ADV-HOSTS-006.md)

Freeze the same inputs for each condition and detect missing, mismatched or repeated answers.

## Behavioral Change

The scorer pairs each task across four conditions and can verify the whole run offline.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-HOSTS-009.
- [ ] Verify a short public lesson using the same Wasm interpreter as the evaluations.
- [ ] Separate visible questions from private data. Hold the original reference and question fixed.
- [ ] Check paired changes, denominator integrity and replay with public controls.

## Bug Fixes

None recorded at planning time.

## Automation Design and Oracle

Use the Phase 14 oracle unchanged. Check known gains, losses and ties independently. Preserve private evidence by task ID.

## Test Data and Environment

Run public controls against kforth v0.12.0 in Wasmtime. No model is needed to test the comparison logic.

## Control Validation

Reject changed prompts, omitted items, duplicate IDs and wrong example answers before accepting a tally.

## Stability and Operations

The hosts component owns the offline replay. Freeze the scoring code, inputs, protocol and Wasm. Keep previous trial evidence reproducible.

## Risk + Rollback

Quarantine an incomplete or contaminated run. Keep the original Phase 14 scorer and report available.

## Evidence

- [ ] Freeze the same inputs for each condition and detect missing, mismatched or repeated answers.
- [ ] Demonstrate reproducibility and record remaining limitations.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. What must be identical across the four runs?
2. When do equal scores conceal a change?
3. What reaches the model?
4. Which drift must invalidate replay?
