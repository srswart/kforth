---
advance:
  id: "ADV-HOSTS-010"
  title: "Compare Qwen3 sizes with and without worked kforth lessons"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "core"]
  started_at: "2026-12-19T09:46:21.383194085+00:00"
  implementation_completed_at: 2026-12-19T10:01:06.890963318Z
  review_time_estimate_minutes: 80
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 44
  risk_flags: []
  evidence: [tests:e2e, evaluation:quality, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: evaluation
  facets: [quality]
  work_products: []
  practices:
    quality_protocol:
      status: applied
  status: complete
---

## Objective

[Phase 14A](../../../../docs/roadmap.md#phase-14a) · Follows [ADV-HOSTS-009](ADV-HOSTS-009.md)

Publish paired changes and complete denominators without disclosing private cases.

## Outcome

Measure the change after adding a fixed tutorial at each model size. Compare the models under each prompt.

## Planned Work

- [x] Confirm the working branch for ADV-HOSTS-010.
- [x] Lock weights, instructions, lesson examples, sample and decoding choices before inference.
- [x] Validate fresh held-out compositions and references without exposing answers.
- [x] Run both models under both prompts. Verify replay and publish aggregate findings and lessons.

## Bug Fixes

None recorded.

## Quality Risks

Watch for teaching overlap, changes to decoding settings, truncation and selective reporting.

## Test Scope and Method

Collect one independent answer per prompt. Use the [fixed protocol](../../../../docs/tech-direction/model-comparison.md).

## Coverage

Eight each of trace, diagnosis, repair and writing. All 16 reference definitions passed three probes each. Valid and rejected ownership cases were covered. The two models each saw all 32 tasks with and without eleven worked examples.

## Findings and Disposition

The [results](../../../../docs/evaluations/phase-14a.md) show 1/32 with the reference and 3/32 with the lesson at both sizes. The 1.7B model gained three answers and lost one after teaching. All ten invalid object-wrapped traces from that model also contained incorrect stacks. All completions counted, including one truncated response. A further trial could ask for intermediate states and retain a strict final stack field.

## Residual Risk

One trial on two checkpoints in one family cannot establish general learnability or isolate parameter count from training differences.

## Risk + Rollback

Quarantine an incomplete or contaminated run. Keep the original Phase 14 scorer and report available.

## Evidence

- [x] Publish paired changes and complete denominators without disclosing private cases.
- [x] Demonstrate reproducibility and record remaining limitations.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work`, d6f5292 pinned the scorer and examples. The protocol at 23643b4 predates collection. The final normalized overlap check and reference execution took place before freeze 041ec9743cdba444a591347a6dcd5957cd14f24d57b8f6328e1edd99c09e47a2. No private questions or logs went into Git.
- The Qwen3-0.6B and 1.7B checkpoints each answered 32 identical questions with each prompt. At 0.6B the lesson gained two correct answers. At 1.7B it gained three and lost one. Both totals rose from 1/32 to 3/32. Code correctness rose from 0 to 1 and from 1 to 2 out of 16 respectively.
- Four logs and all scores replayed without the models. An independent comparison of solved task IDs verified 128 responses and every per-skill contrast. The original Phase 14 replay stayed identical. All nine evaluation tests and 205 workspace tests passed. All 13 public example and counterexample checks for lessons 63–66 passed.
- The [sixteen code tasks](../../../../docs/evaluations/phase-14a.md) and the skill totals must be interpreted separately. The post-run wrapper inspection left the frozen rubric unchanged. Review the design, public lessons and aggregate counts separately. The private archive is needed for item-level replication.

## Check for Understanding

1. Why would changing just a word name and an integer literal still leave a teaching example too close to a private task?
2. How can three gains and one loss produce the same final score as two gains with no losses?
3. What would accepting the larger model’s object-wrapped arrays change in the score, and how was this checked?
4. Why did checker acceptance decline while coding success increased at 1.7B?
5. How many distinct problems support the comparison, and what would you change to distinguish the effect of extra text from worked examples?
