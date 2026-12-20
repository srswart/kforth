---
advance:
  id: "ADV-HOSTS-018"
  title: "Replay matched trials and detect false acceptances"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "synth", "core"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 25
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

[Phase 20D](../../../../docs/roadmap.md#phase-20d) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-d) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-CORE-017](ADV-CORE-017.md), [ADV-HOSTS-017](ADV-HOSTS-017.md).

Replay all proposal attempts, gate decisions and independent scores without contacting a model.

## Behavioral Change

Reproduce an accepted but wrong answer, a rejected answer and a genuine solution. Detect a missing attempt, modified seed, incorrect tie break and deliberately leaked oracle canary.

## Planned Implementation Tasks

- [ ] Inspect `tests/evaluation` and the relevant CFUNotes on the working branch.
- [ ] Prove the oracle detects the negative control before counting passing runs.
- [ ] Apply A through D with identical splits. Recompute gate and oracle results separately and compare tallies against hand-scored controls before any live run.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Automation Design and Oracle

Hand-score synthetic trials and retain their proposal order. Score hidden answers only after selection.

## Test Data and Environment

Use synthetic controls in a clean workspace. Record fixture digests, tools and runner versions.

## Control Validation

A well-typed wrong body must count as a false accept when the weak gate accepts it. An incomplete log must stop scoring.

## Stability and Operations

Repeat from clean state and compare ordered results. Preserve the input revision and first divergent observation for the host suite owner.

## Risk + Rollback

Replaying stored verdicts can conceal a gate regression. Reject incomplete traces and quarantine discrepant runs.

## Evidence

- [ ] Archive positive and negative control results, expected outcomes and repeat-run traces.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which outcome describes a body accepted by the gate but rejected by the oracle?
2. Where must the scorer wait for winner selection before revealing oracle cases?
3. Why can replaying only successful attempts alter a tie break?
4. How would you detect an evaluator that mislabels infrastructure failures as wrong answers?
