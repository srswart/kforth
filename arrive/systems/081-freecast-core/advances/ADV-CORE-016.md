---
advance:
  id: "ADV-CORE-016"
  title: "Solve selected goals offline and publish changes atomically"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "synth"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["concurrency", "public_api"]
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: planned
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-SYNTH-004](ADV-SYNTH-004.md), [ADV-CORE-015](ADV-CORE-015.md).

Expose `kforth solve file.kf [--goal name] [--offline]` as the sole writer of accepted source bodies.

## Behavioral Change

Solve one of two goals and preserve its sibling. Refuse no examples and no laws, warn below three examples without laws and leave the original file intact after failed search.

## Planned Implementation Tasks

- [ ] Inspect `src/driver/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Wire enumeration and replay to bounded search. Recheck the input revision before atomic publication, display changed bodies and record their provenance. Exercise interruption and concurrent edits.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A stale solve could overwrite a newer lock. Stop publication on a revision conflict and preserve the previous bytes.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. How many of two examples are withheld?
2. Where should the driver detect a changed source after search?
3. Why does an empty specification demand refusal even for a well-typed body?
4. How can a multi-goal run avoid a partially visible update?
