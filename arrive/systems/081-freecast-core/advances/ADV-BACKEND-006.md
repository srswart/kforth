---
advance:
  id: "ADV-BACKEND-006"
  title: "Run isolated tasks on bounded native Rust threads"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "repl", "core", "hosts"]
  started_at: "2026-12-18T16:05:58.388074079+00:00"
  implementation_completed_at: 2026-12-19T02:42:29.959526173Z
  review_time_estimate_minutes: 33
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 14
  risk_flags: ["concurrency"]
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

[Phase 12A](../../../../docs/roadmap.md#phase-12a) · [Concurrency design](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-RUNTIME-007](ADV-RUNTIME-007.md)

Execute independent work in parallel on native builds and the terminal REPL under the same task rules.

## Behavioral Change

The caller can launch two jobs, wait for either by handle and recover from a worker failure without exposing a mutable session to another thread.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-BACKEND-006.
- [x] Construct owned Rust payloads that satisfy `Send`. Convert string snapshots at the boundary and keep session-local reference counts, stacks and storage on their original thread.
- [x] Bound native worker count. Avoid blocking a worker on queued child work when capacity is exhausted. Reap jobs after normal completion, failure or cancellation.
- [x] Teach the difference between transferring a value and sharing a reference. Compare a single-worker run with an instrumented multi-worker run.

## Bug Fixes

None recorded.

## Risk + Rollback

A full pool can stall while parents wait for children. Keep the cooperative executor available and withdraw parallel dispatch if progress or cleanup fails.

## Evidence

- [x] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [x] Use a synchronization point to show actual overlap on two available workers. Compare results against the cooperative run and independent answers.
- [x] Run under a one-worker limit, exercise failure and repeat. Check that all slots are released and no stale result reaches the next submission.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work` the gated test at 2999704 saw the same thread twice. After dispatch it passed both completion orders on distinct native threads. `cargo test --test tasks` passed at worker limits 0, 1 and 2, including repeated child failure and a clean submission.
- The generated native program returned 500 at each limit. Lesson 51 traces snapshot detachment. Review the gating test and implementation separately. Updated the existing instruction-limit note anchor after adding the thread scope.

## Check for Understanding

1. Why does a record require recursive conversion even if its outer container could be shared?
2. Which data may a scoped interpreter thread borrow?
3. How do two gates distinguish overlap from sequential execution?
4. What happens to a second job when the one worker is occupied?
5. Which drops release worker capacity and reap a failed sibling?
