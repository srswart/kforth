---
advance:
  id: "ADV-RUNTIME-007"
  title: "Give spawn and join scoped ownership rules"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "syntax", "backend", "repl", "hosts", "core"]
  started_at: "2026-12-18T16:05:58.388074079+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["concurrency", "public_api"]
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

[Phase 12A](../../../../docs/roadmap.md#phase-12a) · [Concurrency design](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-CHECKER-016](ADV-CHECKER-016.md)

Use a typed handle to connect a task’s private stacks to its caller. Establish predictable behavior on a single executor before adding parallel hosts.

## Behavioral Change

The proposed `spawn` consumes the input and an execution token. `join` consumes the handle exactly once and pushes its result. A failed child fails its scope.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-RUNTIME-007.
- [ ] Teach the checker to track pending handles through both stacks, branches and loops. Disallow copying, abandoning, storing or leaking a handle. Exclude task operations from compile-time evaluation.
- [ ] Implement isolated frames, bounded scheduling, shared submission budgets and cancellation. Drain siblings on failure and roll back failed interactive submissions.
- [ ] Use the same checked task semantics in the interpreter and generated Rust. Retain a cooperative path for hosts without workers. Add a stack trace and a counterexample to the lessons.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A discarded handle can leave work running after reset. Invalidate the scope before cleanup and disable task entry if the scheduler cannot contain its children.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] Trace two square tasks for 10 and 20. Require 500 and an unchanged caller prefix even if the second child finishes first.
- [ ] Reject a copied handle and a branch that skips a join. A fault in one child must cancel its sibling and preserve the previous session.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. What is on the parent stack after each spawn in the square example?
2. How does `join` know which result type to push?
3. Why is matching the stack height insufficient when one branch leaves a pending task?
4. What budget would a child inherit if its parent had already spent half the submission limit?
