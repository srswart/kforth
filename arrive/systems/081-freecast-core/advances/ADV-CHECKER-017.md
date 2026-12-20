---
advance:
  id: "ADV-CHECKER-017"
  title: "Check assertion stacks in independent frames"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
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

[Phase 20A](../../../../docs/roadmap.md#phase-20a) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-a)

Depends on [ADV-SYNTAX-008](ADV-SYNTAX-008.md).

Lower integer comparisons and expected traps into checked test instructions outside the production dictionary.

## Behavioral Change

Accept `T{ 1 2 -> 1 2 }T`. Reject an extra expected value, a leftover owner, a return-stack leak and `T{ drop -> trap }T` before execution.

## Planned Implementation Tasks

- [ ] Inspect `src/checker/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Build fresh frames per side. Track spans for `Assert` and `ExpectTrap` and keep test helpers out of public lookup.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Leaking the left stack into the right hides underflow. Reject test declarations until independent frame checking is restored.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. What remains on each side of `T{ 7 dup -> 7 7 }T`?
2. How does the checker exclude a reference to a staged test helper?
3. Why can `trap` never repair a missing operand?
4. How would you compare a string length while ending its shared loan?
