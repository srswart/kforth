---
advance:
  id: "ADV-HOSTS-009"
  title: "Verify matched comparisons of model size and teaching material"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "core"]
  started_at: "2026-12-19T09:46:21.358928537+00:00"
  implementation_completed_at: 2026-12-19T09:50:19.570751112Z
  review_time_estimate_minutes: 57
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 30
  risk_flags: []
  evidence: [tests:unit, tests:integration, automation:controls, docs:updated]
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

[Phase 14A](../../../../docs/roadmap.md#phase-14a) · Follows [ADV-HOSTS-006](ADV-HOSTS-006.md)

Freeze the same inputs for each condition and detect missing, mismatched or repeated answers.

## Behavioral Change

The scorer pairs each task across four conditions and can verify the whole run offline.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-HOSTS-009.
- [x] Verify a short public lesson using the same Wasm interpreter as the evaluations.
- [x] Separate visible questions from private data. Hold the original reference and question fixed.
- [x] Check paired changes, denominator integrity and replay with public controls.

## Bug Fixes

None recorded.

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

- [x] Freeze the same inputs for each condition and detect missing, mismatched or repeated answers.
- [x] Demonstrate reproducibility and record remaining limitations.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work` the public comparison controls and executable tutorial landed at dd0f2fe. Run `python -m unittest discover -s tests/evaluation` with the documented dependencies. All nine tests passed. The new controls caught a reversed subtraction answer, a misclassified copy, a trailing space, duplicate and missing responses, changed questions and an already-correct repair.
- The same total of 1/4 in two scripted runs hid a gain and a loss. Pairing by task identified both. All 11 worked examples ran in the pinned v0.12.0 Wasm interpreter. Both GGUF checkpoints loaded locally and returned an answer to a public arithmetic smoke test.
- The separate runner verifies the four matched inputs before generation and preserves the original replay path. The original protocol, adapter and scoring code are unchanged.

## Check for Understanding

1. What stack should the first worked example leave after swap and subtraction?
2. Which differences between the two models are controlled, and why would another tokenizer family matter?
3. What do the request and checkpoint digests establish about what each model saw?
4. How can an unchanged total hide both improvement and regression?
5. Why keep the new comparison in a separate file when the old trial already has a replay command?
