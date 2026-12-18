---
advance:
  id: "ADV-WEB-014"
  title: "Run browser tasks in isolated Wasm Web Workers"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "runtime", "repl", "hosts", "core"]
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

[Phase 12A](../../../../docs/roadmap.md#phase-12a) · [Concurrency design](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-BACKEND-006](ADV-BACKEND-006.md)

Let the browser REPL run tasks while the page stays responsive. Keep the synchronous compiled Wasm interface available.

## Behavioral Change

The parent waits for a result without blocking the UI. Workers receive checked code and plain data. Reset invalidates outstanding requests and ignores late replies.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-WEB-014.
- [ ] Add a resumable request path around the current synchronous browser adapter. Match results by session generation and task identity before publishing.
- [ ] Instantiate isolated workers with the correct dictionary revision and typed payloads. Keep page objects on the UI thread and handle failed startup and teardown.
- [ ] Exercise the standalone playground offline and the cooperative fallback. Explain why synchronous compiled exports need a different execution path.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A delayed reply could commit into a new session. Invalidate old requests and use the bounded fallback where worker creation is unavailable.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] Hold a worker result behind a test signal. Confirm that the page processes a UI action before release, then check the result against 500.
- [ ] Reset mid-task, deliver the late reply and inspect the new session. Run offline without workers and verify synchronous compiled exports still work.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. What should the UI display while a join is suspended?
2. How does the adapter distinguish a reply from an earlier session that reused the same task ID?
3. Why would sending a raw token index to a fresh Wasm instance select the wrong word?
4. Which execution path could keep a compiled integer export synchronous?
