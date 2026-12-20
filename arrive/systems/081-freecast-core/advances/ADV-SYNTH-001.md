---
advance:
  id: "ADV-SYNTH-001"
  title: "Identify specifications and encode solution locks"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth", "checker", "packages"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["caching", "public_api"]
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

Depends on [ADV-CHECKER-020](ADV-CHECKER-020.md), [ADV-PACKAGES-004](ADV-PACKAGES-004.md).

Bind each goal to its exact specification, permitted vocabulary and recorded candidate in `kforth.solve.lock`.

## Behavioral Change

Reordering unrelated declarations must preserve identity. Changing a law or limit reopens the goal. An effect change schedules revalidation. Reject a mismatched body hash or duplicate entry.

## Planned Implementation Tasks

- [ ] Inspect `src/synth` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Version and sort qualified entries. Include canonical restriction, clause, example and law bytes, seeds, provenance and passed counts. Round-trip body text containing delimiters with bounded decoding.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Ambiguous field boundaries allow accidental identity reuse. Reject unrecognized formats and require explicit regeneration.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which digest changes when one expected integer changes?
2. How does the encoder keep a timestamp outside behavioral identity?
3. Why does a matching vocabulary digest fail to guarantee the same behavior?
4. How should two modules with the same local goal name be ordered?
