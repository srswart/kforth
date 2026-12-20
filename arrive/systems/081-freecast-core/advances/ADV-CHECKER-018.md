---
advance:
  id: "ADV-CHECKER-018"
  title: "Resolve specification slots without changing word bodies"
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

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-SYNTAX-009](ADV-SYNTAX-009.md).

Bind names to fixed slots in private clauses and laws while ordinary bodies remain point-free.

## Behavioral Change

Reject an unused slot, `v` and `V` together, a result read in a precondition and an owned input read after consumption. Accept shared input inspection followed by a move in the body.

## Planned Implementation Tasks

- [ ] Inspect `src/checker/quotation.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Resolve input and output scopes, diagnose shadowing and type each clause and law as a single integer flag. Retain ordinary unnamed effects.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A captured owner can change the body’s legal moves. Reject affected named forms and keep the ordinary effect checker.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. What does a second read of an integer slot push?
2. Where should a law retrieve generated inputs if its expression starts empty?
3. Why does reading a consumed string in a guarantee fail?
4. How can a guarantee refer to the original integer after the body changes the stack?
