---
advance:
  id: "ADV-SYNTH-006"
  title: "Revalidate shared bodies by content identity"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["caching"]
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

[Phase 20E](../../../../docs/roadmap.md#phase-20e) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-e) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-HOSTS-019](ADV-HOSTS-019.md).

**Conditional.** Start only after a recorded 20D go decision. On hold, defer this work.

Reuse a candidate by specification and body hash only after a recorded Phase 20D go decision.

## Behavioral Change

A second request avoids a proposer call while still running the full gate. Fail safely after corrupting cached bytes or changing a helper without altering its signature.

## Planned Implementation Tasks

- [ ] Inspect `src/synth` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Bound and version local entries, require explicit sharing, recompute both identities and revalidate in the current vocabulary. Keep the reviewed solution lock authoritative for builds.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A cache hit can bypass review or leak source. Disable cache reads and keep verified lock-only builds.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. How many gate runs should two successful identical requests produce?
2. Where should the reader verify the retrieved bytes against their digest?
3. Why could a candidate from another project resolve a name differently?
4. How can an interrupted cache write avoid creating a false hit?
