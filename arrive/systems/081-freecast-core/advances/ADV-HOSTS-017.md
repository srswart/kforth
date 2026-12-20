---
advance:
  id: "ADV-HOSTS-017"
  title: "Freeze a private goal set and independent oracles"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "synth"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 40
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: enablement
  facets: [quality]
  work_products: [test_data]
  status: planned
---

## Objective

[Phase 20D](../../../../docs/roadmap.md#phase-20d) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-d) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-HOSTS-016](ADV-HOSTS-016.md), [ADV-HOSTS-010](ADV-HOSTS-010.md).

Freeze 48 novel goals with independent human-written oracle cases and preregister the trial before generation.

## Outcome

Verify exactly 16 arithmetic, 16 ownership and 16 structure goals. Each oracle must accept a reviewed answer and reject a plausible faulty one. Verify no overlap with practice or training data.

## Planned Work

- [ ] Inspect `tests/evaluation` and the relevant CFUNotes on the working branch.
- [ ] Validate the controls and seal the task manifest before sampling.
- [ ] Freeze split seeds, primary model, two Qwen3 sizes, hosted identity, decision thresholds, privacy terms, costs and protocol digests before drawing answers.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Required Scenarios

Review arithmetic boundaries, ownership transfers and record or token dispatch. Include public controls and separate scored cases.

## Provenance and Privacy

Use synthetic tasks with recorded authorship and human-reviewed answers. Restrict access to the evaluation team, document retention and exclude all trial material from training.

## Setup, Reset, and Cleanup

Restore a digest-pinned snapshot for each run. Clear scratch state across conditions, retain the audited manifest and remove temporary private copies.

## Risk + Rollback

Leaked answers invalidate a comparison. Quarantine the affected corpus and register a clean replacement before running.

## Evidence

- [ ] Archive the provenance review, split audit, control scores and frozen protocol digest.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. How many goals in the ownership group must exercise the oracle?
2. Where should hidden examples live relative to public controls?
3. Why would deriving expected values from the gate bias the result?
4. How can a string-moving task be scored with integer assertions?
