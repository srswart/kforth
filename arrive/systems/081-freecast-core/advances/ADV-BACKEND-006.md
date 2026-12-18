---
advance:
  id: "ADV-BACKEND-006"
  title: "Run isolated tasks on bounded native Rust threads"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "repl", "core", "hosts"]
  started_at: "2026-12-18T16:05:58.388074079+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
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

[Phase 12A](../../../../docs/roadmap.md#phase-12a) · [Concurrency design](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-RUNTIME-007](ADV-RUNTIME-007.md)

Execute independent work in parallel on native builds and the terminal REPL under the same task rules.

## Behavioral Change

The caller can launch two jobs, wait for either by handle and recover from a worker failure without exposing a mutable session to another thread.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-BACKEND-006.
- [ ] Construct owned Rust payloads that satisfy `Send`. Convert string snapshots at the boundary and keep session-local reference counts, stacks and storage on their original thread.
- [ ] Bound native worker count. Avoid blocking a worker on queued child work when capacity is exhausted. Reap jobs after normal completion, failure or cancellation.
- [ ] Teach the difference between transferring a value and sharing a reference. Compare a single-worker run with an instrumented multi-worker run.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A full pool can stall while parents wait for children. Keep the cooperative executor available and withdraw parallel dispatch if progress or cleanup fails.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] Use a synchronization point to show actual overlap on two available workers. Compare results against the cooperative run and independent answers.
- [ ] Run under a one-worker limit, exercise failure and repeat. Check that all slots are released and no stale result reaches the next submission.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. Which value does the first handle return if the second worker finishes first?
2. Where must an interpreter string leave its local reference-counted representation?
3. Why can a parent waiting inside a one-thread pool stall the entire job?
4. How could a test prove two workers overlapped without a timing threshold?
