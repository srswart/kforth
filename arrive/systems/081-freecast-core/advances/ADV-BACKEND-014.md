---
advance:
  id: "ADV-BACKEND-014"
  title: "Execute scoped tasks with a bounded Wasm scheduler"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "checker"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 90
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-BACKEND-013](ADV-BACKEND-013.md)

Preserve task ownership, worker isolation, shared budgets and failure propagation on a single browser thread.

## Behavioral Change

Independent jobs can complete in either order. Joining a handle retrieves the corresponding result exactly once.

## Planned Implementation Tasks

- [ ] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Compare `src/runtime/tasks.rs` and `tests/tasks.rs` with generated Rust. Model private stacks, transfer accounting and per-entry limits.
- [ ] Emit cooperative work and joins with cancellation and cleanup on failure. Keep the checker's transitive worker restrictions.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A leaked job could consume the next call's budget. Disable task emission if a fresh entry can observe an abandoned handle.

## Evidence

- [ ] Match `total() = 500` and `difference() = -300` from the task definitions in `examples/tasks.kf` using a focused fixture until channels land.
- [ ] Test the ninth live job, a trapping worker and a successful retry. Reject a copied handle and a hidden mutable-state read.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What does the parent hold immediately after the first `join` in `difference`?
2. Where are per-worker stacks separated from the shared counters in `src/runtime/tasks.rs`?
3. Why would refunding steps on join let a sequence of short jobs escape the limit?
4. What observable behaviors should agree between native threads and cooperative execution?
