---
advance:
  id: "ADV-REPL-006"
  title: "Inspect and solve goals transactionally in the terminal"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "synth", "core"]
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

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-CORE-016](ADV-CORE-016.md).

Expose `goals`, `solve limit` and `see limit` as explicit session operations.

## Behavioral Change

Inspect an open goal, accept a body and execute it. Exhaust another search and verify the stack, definitions, tokens and prior accepted word are unchanged.

## Planned Implementation Tasks

- [ ] Inspect `src/repl/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Check existing `solve` and `goals` definitions for collisions and document the dispatch rule. Never silently redirect a valid expression to search. Keep incomplete goal state separate from the executable dictionary. Reuse the submission transaction for final publication and display proposer, attempts and origin.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A failed replacement could invalidate earlier tokens. Discard pending changes and restore the last committed dictionary.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which fields should `goals` show before and after resolution?
2. Where does a tentative body become callable in the session?
3. Why is restoring just the stack insufficient after a failed solve?
4. How would an existing user word named `goals` complicate prompt dispatch?
