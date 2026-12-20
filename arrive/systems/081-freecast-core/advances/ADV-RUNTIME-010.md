---
advance:
  id: "ADV-RUNTIME-010"
  title: "Run assertions without committing state"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "repl"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["concurrency"]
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

Depends on [ADV-CHECKER-017](ADV-CHECKER-017.md).

Observe assertions in discard-only transactions with the existing work budgets.

## Behavioral Change

Write a cell, mutate a buffer and print in a passing case. A second case, a failing case and the next prompt must see the original state and no leaked output.

## Planned Implementation Tasks

- [ ] Inspect `src/runtime/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Give each side the same baseline. Join workers, release loans and restore session state on success, failure, trap or cancellation. Distinguish budget errors from infrastructure faults.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Committing a successful probe makes order matter. Disable assertion execution and retain ordinary submission behavior.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which value does a later read observe after a passing write?
2. Where must the runtime discard output relative to comparing results?
3. Why is a failed expected expression an error even if the actual side traps?
4. How would you detect a worker that outlives its assertion?
