---
advance:
  id: "ADV-RUNTIME-007"
  title: "Give spawn and join scoped ownership rules"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "syntax", "backend", "repl", "hosts", "core"]
  started_at: "2026-12-18T16:05:58.388074079+00:00"
  implementation_completed_at: 2026-12-19T02:41:08.464159806Z
  review_time_estimate_minutes: 65
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 34
  risk_flags: ["concurrency", "public_api"]
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "No preparatory refactor needed for this change."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 12A](../../../../docs/roadmap.md#phase-12a) · [Concurrency design](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-CHECKER-016](ADV-CHECKER-016.md)

Use a typed handle to connect a task’s private stacks to its caller. Establish predictable behavior on a single executor before adding parallel hosts.

## Behavioral Change

The proposed `spawn` consumes the input and an execution token. `join` consumes the handle exactly once and pushes its result. A failed child fails its scope.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-RUNTIME-007.
- [x] Teach the checker to track pending handles through both stacks, branches and loops. Disallow copying, abandoning, storing or leaking a handle. Exclude task operations from compile-time evaluation.
- [x] Implement isolated frames, bounded scheduling, shared submission budgets and cancellation. Drain siblings on failure and roll back failed interactive submissions.
- [x] Use the same checked task semantics in the interpreter and generated Rust. Retain a cooperative path for hosts without workers. Add a stack trace and a counterexample to the lessons.

## Bug Fixes

None recorded.

## Risk + Rollback

A discarded handle can leave work running after reset. Invalidate the scope before cleanup and disable task entry if the scheduler cannot contain its children.

## Evidence

- [x] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [x] Trace two square tasks for 10 and 20. Require 500 and an unchanged caller prefix even if the second child finishes first.
- [x] Reject a copied handle and a branch that skips a join. A fault in one child must cancel its sibling and preserve the previous session.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work` three new tests at c58feef failed against the unimplemented executor and handle rules. After f7bef0c, `cargo test --test tasks` passed all five tests and the frozen workspace suite passed. The generated native program moved a record owning text and printed 500.
- Lesson 50 gives the stack trace and the counterexample. Separate test, implementation and evidence commits keep the shared helper and emitted Rust reviewable.

## Check for Understanding

1. What are both stacks just after saving h10 and joining h20?
2. How does the checker catch a hidden drop by nip?
3. Why can a task cross an IF join but never a word return?
4. What would a division test with an oversized sibling actually measure?
5. Which entry points must reset the budget after a failed scope?
