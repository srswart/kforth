---
advance:
  id: "ADV-CHECKER-019"
  title: "Check clause purity through calls and token flow"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "bindings"]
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

Depends on [ADV-CHECKER-018](ADV-CHECKER-018.md), [ADV-BINDINGS-004](ADV-BINDINGS-004.md).

Establish a stricter, transitive purity check for private clauses and assumptions.

## Behavioral Change

Accept a pure comparison through a helper. Reject hidden printing, mutation, mutable global reads, UI, task or channel work and an unresolved token call, even behind a branch.

## Planned Implementation Tasks

- [ ] Inspect `src/checker/workers.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Reuse token-flow edges with a clause-specific allowlist. Inspect binding effects and verify all shared loans end inside the clause.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Worker eligibility permits effects unsuitable for a predicate. Disable indirect clause calls and fail closed on unknown targets.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. What flag should a pure `3 4 <=` clause return?
2. How would the reachability walk follow a token through a loop back edge?
3. Why can a helper safe for workers still be impure here?
4. Which fixture would reveal an escaped shared loan before a later mutation?
