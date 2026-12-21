---
advance:
  id: "ADV-HOSTS-018"
  title: "Replay matched trials and detect false acceptances"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "synth", "core"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T03:18:06Z
  review_time_estimate_minutes: 25
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 110
  risk_flags: []
  evidence: ["automation:controls", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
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

[Phase 20D](../../../../docs/roadmap.md#phase-20d) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-d) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-CORE-017](ADV-CORE-017.md), [ADV-HOSTS-017](ADV-HOSTS-017.md).

Replay all proposal attempts, gate decisions and independent scores without contacting a model.

## Behavioral Change

Reproduce an accepted but wrong answer, a rejected answer and a genuine solution. Detect a missing attempt, modified seed, incorrect tie break and deliberately leaked oracle canary.

## Implementation Tasks

- [x] Inspected `tests/evaluation` and the relevant CFUNotes on the working branch.
- [x] Prove the oracle detects the negative control before counting passing runs.
- [x] Apply A through D with identical splits. Recompute gate and oracle results separately and compare tallies against hand-scored controls before any live run.
- [x] Verified the worked trace, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Rejecting a mismatched prompt left a response pending on the shared pipe. Closing that exchange restored the next control.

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

- [x] `python3 -m unittest discover -s tests/synthesis -p test_controls.py` passed. Every one of the 336 recorded searches replayed with identical semantics. The separate simulated comparison also replayed all 480 cells.
- [x] Verified [Lesson 138](../../../../docs/learning/phase-20d.md#138--can-replay-repair-a-bad-score) and the [pilot evidence](../../../../docs/evaluations/phase-20d.md).
- [x] Checked the [CFUNote evidence](../../../evidence/ADV-HOSTS-018.json) and question links.

## CI Evidence Notes

Local validation passed strict Clippy, 391 workspace tests, 14 research controls and six installer tests. Live provider access was untested. The combined change scored 110 at `94c72d8` relative to `4de48b8`. Review the focused commits below separately. The shared gate, prompt boundary and replay protocol must agree across these changes. The [report](../../../../docs/evaluations/phase-20d.md) records the limitations.

## Changes Made

`62cf3cc` and `29c5458` separate search, scoring and replay. `90e973f` and `619b4da` test isolation across controls. The harness accepts independently supplied inputs, so its mechanics can be verified while formal data review remains pending.

## Check for Understanding

1. What score does `drop 1` earn when the public example uses zero and the oracle uses 37?
2. Where in `trial.run` does a winning body become eligible for scoring?
3. Why must replay reconstruct a failed attempt even if the final body is unchanged?
4. How can an exception comparing a prompt corrupt the next run on the same pipe?
5. Which fields should be preserved as measurements but excluded from semantic equality?
