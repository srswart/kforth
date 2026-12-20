---
advance:
  id: "ADV-CHECKER-020"
  title: "Resolve goals and confine candidate bodies"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "bindings"]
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

Depends on [ADV-SYNTAX-010](ADV-SYNTAX-010.md), [ADV-STDLIB-005](ADV-STDLIB-005.md).

Resolve associated laws and validate a candidate as an ordinary bounded word in its declaration scope.

## Behavioral Change

Accept `>r max r> min` under a matching restriction. Reject self-reference, another goal, a later definition, hidden staging, a private import, a disallowed loop and token 25.

## Planned Implementation Tasks

- [ ] Inspect `src/checker/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Freeze permitted definitions, public imports, builtins and reviewed bindings. Check indirect reachability, effect, ownership and loan origins. Link later laws by resolved identity and preserve generated source spans.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Resolving against the final dictionary grants extra powers. Keep goals open if a target or association cannot be proven.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. What is on each stack immediately after `>r max` for `5 0 10`?
2. Which dictionary revision determines whether a later helper is legal?
3. How can a typed token defeat a spelling-only filter?
4. How would two imported goals with the same short name acquire distinct laws?
