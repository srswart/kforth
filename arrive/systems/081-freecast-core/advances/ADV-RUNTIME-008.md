---
advance:
  id: "ADV-RUNTIME-008"
  title: "Move typed messages through bounded channels"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "syntax", "backend", "web", "repl", "hosts", "core"]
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

[Phase 12A](../../../../docs/roadmap.md#phase-12a) · [Concurrency design](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-WEB-014](ADV-WEB-014.md)

Exchange owned messages between tasks in one scope without sharing mutable memory.

## Behavioral Change

A sender gives up an owned payload. The receiver obtains it once. A full channel suspends the sender and closing the peer wakes blocked tasks.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-RUNTIME-008.
- [ ] Define scope-local typed endpoints, single ownership, ordered delivery, capacity and close behavior. Prevent endpoints from escaping and prohibit reference payloads.
- [ ] Use scheduler-managed waits for send and receive across all executors. Charge queued data to the scope and specify how to detect a scope with no possible progress.
- [ ] Trace ownership before and after sending a string. Show how a stalled producer can recover through cancellation.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Unbounded queues exhaust memory and circular waits can stall a scope. Enforce limits and cancel a stalled scope. Disable channel operations independently of basic tasks if needed.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] Send two distinct messages through a capacity-one channel. Confirm suspension, ordered delivery and exactly one receiver owner per message.
- [ ] Reject a mismatched payload and reuse after a move. Close a blocked peer, exercise cancellation and confirm all task and byte charges are released.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. Who owns a message between a successful send and a receive?
2. Why must the second send wait if a capacity-one queue is still full?
3. Which blocked tasks need waking when a receiver closes?
4. How could two workers wait forever even if every transferred value is safe?
