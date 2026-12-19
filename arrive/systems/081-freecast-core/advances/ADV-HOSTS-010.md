---
advance:
  id: "ADV-HOSTS-010"
  title: "Compare Qwen3 sizes with and without worked kforth lessons"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "core"]
  started_at: "2026-12-19T09:46:21.383194085+00:00"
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
  mode: evaluation
  facets: [quality]
  work_products: []
  status: planned
---

## Objective

[Phase 14A](../../../../docs/roadmap.md#phase-14a) · Follows [ADV-HOSTS-009](ADV-HOSTS-009.md)

Publish paired changes and complete denominators without disclosing private cases.

## Outcome

Measure the change after adding a fixed tutorial at each model size. Compare the models under each prompt.

## Planned Work

- [ ] Confirm the working branch for ADV-HOSTS-010.
- [ ] Lock weights, instructions, lesson examples, sample and decoding choices before inference.
- [ ] Validate fresh held-out compositions and references without exposing answers.
- [ ] Run both models under both prompts. Verify replay and publish aggregate findings and lessons.

## Bug Fixes

None recorded at planning time.

## Quality Risks

Watch for teaching overlap, changes to decoding settings, truncation and selective reporting.

## Test Scope and Method

Collect one independent answer per prompt. Use the [fixed protocol](../../../../docs/tech-direction/model-comparison.md).

## Coverage

Cover trace, diagnosis, repair and writing, including ownership. Keep both successful and rejected cases.

## Findings and Disposition

Pending the matched trial.

## Residual Risk

One trial on two checkpoints in one family cannot establish general learnability or isolate parameter count from training differences.

## Risk + Rollback

Quarantine an incomplete or contaminated run. Keep the original Phase 14 scorer and report available.

## Evidence

- [ ] Publish paired changes and complete denominators without disclosing private cases.
- [ ] Demonstrate reproducibility and record remaining limitations.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. What is the first-answer denominator?
2. What did the tutorial change?
3. How could overlap bias the result?
4. What conclusions would require another trial?
