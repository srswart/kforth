---
advance:
  id: "ADV-HOSTS-006"
  title: "Evaluate a small model on held-out kforth tasks"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "core"]
  started_at: "2026-12-18T15:53:09.881203144+00:00"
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

[Phase 14](../../../../docs/roadmap.md#phase-14) · [Evaluation guidance](../../../../docs/learning/checks.md#a-future-small-model-trial) · Follows [ADV-HOSTS-005](ADV-HOSTS-005.md)

Find out which kforth tasks a small language model can solve unaided and which benefit from compiler feedback.

## Outcome

A reproducible report separates prediction, diagnosis, repair and code generation. A reader can trace failures to evidence while the held-out tasks remain private.

## Planned Work

- [ ] Confirm the working branch for ADV-HOSTS-006.
- [ ] Freeze the teaching set and evaluation protocol before running the trial. Choose and identify a small model and document how prompts are delivered.
- [ ] Create unseen task compositions and independent checks. Run paired trials under the declared feedback policy and retain a private record for replay.
- [ ] Publish aggregate results with denominators and representative failure categories. Use separate public examples to teach the findings.

## Bug Fixes

None recorded at planning time.

## Quality Risks

Watch for overlap with public solutions, ambiguous tasks, missing responses and accidental hints in diagnostics.

## Test Scope and Method

Record language revision, model and version, decoding settings, allowed references, prompt format and retry budget. Start each task in a clean context. Score first answers separately from attempts given compiler diagnostics.

## Coverage

Include all four skills and both successful and rejected ownership cases. Keep complete compositions, answer keys and probes outside the public practice set.

## Findings and Disposition

No results exist yet. Record exclusions, counted failures and uncertainty. Identify specific changes to the lessons supported by the observed errors.

## Residual Risk

A small sample or a single model cannot establish general learnability. Limit conclusions to the tested conditions.

## Risk + Rollback

Leaked answers can inflate apparent transfer. Quarantine affected runs, replace exposed items and record which results were withdrawn.

## Evidence

- [ ] Report correct attempts and totals by skill for first answers and retries. Separate successful compilation from correct behavior.
- [ ] Reproduce the tally from saved responses. Show the effect of one compiler-assisted repair without using a hidden expected answer as feedback.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. A model compiles eight of ten written programs and passes all probes on five. What are its compile rate and overall solution rate?
2. How does a response move from the recorded trial through the scorer to a skill total?
3. Why does changing only the constant in a published exercise give weak evidence of transfer?
4. How would you compare two models fairly if one originally received a compiler diagnostic and the other did not?
