---
advance:
  id: "ADV-SYNTH-002"
  title: "Reject candidates at the first failed gate"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth", "runtime", "backend", "checker"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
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
  facets: [software]
  work_products: [production_code]
  status: planned
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-SYNTH-001](ADV-SYNTH-001.md).

Apply the seven ordered acceptance stages to every untrusted body, including locked and replayed ones.

## Behavioral Change

Inject one failure per stage. Reject a well-typed constant answer, a budget trap disguised as success and a divergent direct result. Report a known resource boundary as inconclusive.

## Planned Implementation Tasks

- [ ] Inspect `src/synth` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Partition examples deterministically before proposal. Instrument contracts throughout. Stop at the first failure and isolate each example and law. Compare integer order and trap classes across interpreter and direct Wasm.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A skipped stage can publish a false success. Disable acceptance and retain the failed stage trace for replay.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. At what stage can an otherwise legal word returning zero fail on `5 0 10`?
2. How does the gate retain clause checks during example execution?
3. Why cannot two matching budget failures count as agreement?
4. What should happen if the direct backend cannot represent a reachable word?
