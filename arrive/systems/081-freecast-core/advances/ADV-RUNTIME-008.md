---
advance:
  id: "ADV-RUNTIME-008"
  title: "Move typed messages through bounded channels"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "syntax", "backend", "web", "repl", "hosts", "core"]
  started_at: "2026-12-18T16:05:58.388074079+00:00"
  implementation_completed_at: 2026-12-19T02:48:45.926478518Z
  review_time_estimate_minutes: 91
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 45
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

[Phase 12A](../../../../docs/roadmap.md#phase-12a) · [Concurrency design](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-WEB-014](ADV-WEB-014.md)

Exchange owned messages between tasks in one scope without sharing mutable memory.

## Behavioral Change

A sender gives up an owned payload. The receiver obtains it once. A full channel suspends the sender and closing the peer wakes blocked tasks.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-RUNTIME-008.
- [x] Define scope-local typed endpoints, single ownership, ordered delivery, capacity and close behavior. Prevent endpoints from escaping and prohibit reference payloads.
- [x] Use scheduler-managed waits for send and receive across all executors. Charge queued data to the scope and specify how to detect a scope with no possible progress.
- [x] Trace ownership before and after sending a string. Show how a stalled producer can recover through cancellation.

## Bug Fixes

None recorded.

## Risk + Rollback

Unbounded queues exhaust memory and circular waits can stall a scope. Enforce limits and cancel a stalled scope. Disable channel operations independently of basic tasks if needed.

## Evidence

- [x] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [x] Send two distinct messages through a capacity-one channel. Confirm suspension, ordered delivery and exactly one receiver owner per message.
- [x] Reject a mismatched payload and reuse after a move. Close a blocked peer, exercise cancellation and confirm all task and byte charges are released.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work` three tests at b965d66 failed on unknown channel. `cargo test --test channels` and `cargo test --lib cancelled_sends` now pass. The native compiled pair of square jobs delivered −300 in queue order.
- Lesson 53 traces capacity, pending sends, closure and deadlock. The repeated cancellation probe inspects owner counts and outstanding jobs and workers. Reviewed tests, implementation and learning material in separate commits.

## Check for Understanding

1. Where are the two owners just before the first recv?
2. Why is a new sender unavailable while the send is suspended?
3. Which operation wakes a blocked send on close and which one reports the error?
4. When does an empty slot establish that no sender can run?
5. How would you check that a cancelled channel releases the last snapshot?
