---
advance:
  id: "ADV-HOSTS-017"
  title: "Freeze a private goal set and independent oracles"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "synth", "checker"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 40
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 110
  risk_flags: []
  evidence: ["tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: enablement
  facets: [quality]
  work_products: [test_data]
  status: in_progress
---

## Objective

[Phase 20D](../../../../docs/roadmap.md#phase-20d) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-d) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-HOSTS-016](ADV-HOSTS-016.md), [ADV-HOSTS-010](ADV-HOSTS-010.md).

Freeze 48 novel goals with independent human-written oracle cases and preregister the trial before generation.

## Outcome

Verify exactly 16 arithmetic, 16 ownership and 16 structure goals. Each oracle must accept a reviewed answer and reject a plausible faulty one. Verify no overlap with practice or training data.

## Work

- [x] Inspected `tests/evaluation` and the relevant CFUNotes on the working branch.
- [x] Validated pilot controls and sealed the synthetic manifest before sampling.
- [x] For the pilot, freeze split seeds, primary model, two Qwen3 sizes, hosted identity, decision thresholds, privacy terms, costs and protocol digests before drawing answers.
- [x] Verified the worked trace, counterexample and exercise. Updated the questions and checked CFUNote anchors.

- [ ] Obtain human-written independent oracle cases and individual human validation on a fresh set before formal registration.

## Bug Fixes

Six record controls exposed missing selector effects. A later newline control showed why serialized JSON needs decoding before overlap checks. All 48 tasks passed the strengthened preflight against the original exclusion files.

## Required Scenarios

Review arithmetic boundaries, ownership transfers and record or token dispatch. Include public controls and separate scored cases.

## Provenance and Privacy

Use synthetic tasks with recorded authorship and human-reviewed answers. Restrict access to the evaluation team, document retention and exclude all trial material from training.

## Setup, Reset, and Cleanup

Restore a digest-pinned snapshot for each run. Clear scratch state across conditions, retain the audited manifest and remove temporary private copies.

## Risk + Rollback

Leaked answers invalidate a comparison. Quarantine the affected corpus and register a clean replacement before running.

## Evidence

- [x] `python3 -m unittest discover -s tests/synthesis -p test_trial.py` passed. All three groups contain 16 problems, and every pilot oracle accepted its reference and rejected its mutant.
- [x] Verified [Lesson 137](../../../../docs/learning/phase-20d.md#137--design-an-oracle-before-seeing-an-answer) and the [pilot evidence](../../../../docs/evaluations/phase-20d.md).
- [x] Checked the [CFUNote evidence](../../../evidence/ADV-HOSTS-017.json) and question links.

## CI Evidence Notes

Local validation passed strict Clippy, 391 workspace tests, 14 research controls and six installer tests. Live provider access was untested. The combined change scored 110 at `94c72d8` relative to `4de48b8`. Review the focused commits below separately. The shared gate, prompt boundary and replay protocol must agree across these changes. The [report](../../../../docs/evaluations/phase-20d.md) records the limitations.

## Changes Made

`62cf3cc` and `d27acb1` exercise a sealed synthetic pilot. `02295b1` and `f4d9366` fix generated record words. `284f741` and `27e0bbc` strengthen exclusions. The formal freeze requires a fresh corpus, attestations for every task and independent review. Assistant-authored controls cannot satisfy those requirements.

## Check for Understanding

1. What do `1+` and `drop 1` leave on inputs zero and −6?
2. Why did checking dictionary entries alone exclude `Pair` field selectors from otherwise valid goals?
3. What evidence should be recorded before the first proposal is drawn?
4. How can a newline defeat a normalized text comparison when a prior trial is stored as JSON?
5. Why would a real provider key leave the independent review requirement unmet?
