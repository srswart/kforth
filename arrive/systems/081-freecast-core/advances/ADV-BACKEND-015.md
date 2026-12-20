---
advance:
  id: "ADV-BACKEND-015"
  title: "Transfer owned messages across bounded Wasm channels"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "checker"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 110
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: [concurrency]
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: in_progress
---

## Objective

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-12a-tasks-and-channels) · Follows [ADV-BACKEND-014](ADV-BACKEND-014.md)

Implement one-slot queues, pending sends, endpoint closure and deterministic deadlock errors.

## Behavioral Change

A caller can queue a second value, receive the first, join the send and drain the channel in order.

## Planned Implementation Tasks

- [ ] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Translate the endpoint transitions in `tests/channels.rs` into direct target cases including task-backed messages and nested text owners.
- [ ] Track the queued and pending payloads separately. Resolve close, receive and join consistently and reclaim all outstanding work after a trap.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A blocked send may spin indefinitely. Use a bounded host watchdog during verification and keep channel emission disabled until deadlock reports agree.

## Evidence

- [ ] Run the complete `examples/tasks.kf` on both Wasm targets. Require `ordered() = -300` and `sizes() = 41` with the other two exports unchanged.
- [ ] Join a blocked send before receiving, close a receiver with pending work and attempt an empty receive. Check the next call starts cleanly.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which two messages account for 41 in `sizes` and where is the pending handle kept?
2. Which transition in `tests/channels.rs` makes a waiting send joinable?
3. Why does moving `join` before the first receive change a valid program into a deadlock?
4. What must happen to a queued worker when the receiver closes before its result arrives?
