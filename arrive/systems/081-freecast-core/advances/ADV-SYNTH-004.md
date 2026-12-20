---
advance:
  id: "ADV-SYNTH-004"
  title: "Enumerate short bodies by effect in a stable order"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth", "checker"]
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

Depends on [ADV-SYNTH-003](ADV-SYNTH-003.md).

Find short offline candidates by stack effect and stable shortest-first enumeration through six words.

## Behavioral Change

Resolve the restricted ordered interval goal repeatably. Keep two equal-looking prefixes distinct when their return stacks differ. Report exhausted search without claiming impossibility.

## Planned Implementation Tasks

- [ ] Inspect `src/synth` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Bound the frontier, observe only shown cases and prune conservatively using typed state, ownership and both stacks. Fix ordering independently of hash table iteration.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Over-pruning loses valid programs. Retain a small unpruned comparison mode for controls and disable an unsound optimization.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Why can four tokens suffice for the ordered interval?
2. What information besides the data stack must a search state retain?
3. How could looking at a hidden input while pruning bias the trial?
4. Which small vocabulary makes exhaustive enumeration a useful control?
