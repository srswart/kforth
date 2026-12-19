---
advance:
  id: "ADV-WEB-014"
  title: "Run browser tasks in isolated Wasm Web Workers"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "runtime", "repl", "hosts", "core"]
  started_at: "2026-12-18T16:05:58.388074079+00:00"
  implementation_completed_at: 2026-12-19T02:46:01.566245879Z
  review_time_estimate_minutes: 75
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 40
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

[Phase 12A](../../../../docs/roadmap.md#phase-12a) · [Concurrency design](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-BACKEND-006](ADV-BACKEND-006.md)

Let the browser REPL run tasks while the page stays responsive. Keep the synchronous compiled Wasm interface available.

## Behavioral Change

The parent waits for a result without blocking the UI. Workers receive checked code and plain data. Reset invalidates outstanding requests and ignores late replies.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-WEB-014.
- [x] Add a resumable request path around the current synchronous browser adapter. Match results by session generation and task identity before publishing.
- [x] Instantiate isolated workers with the correct dictionary revision and typed payloads. Keep page objects on the UI thread and handle failed startup and teardown.
- [x] Exercise the standalone playground offline and the cooperative fallback. Explain why synchronous compiled exports need a different execution path.

## Bug Fixes

None recorded.

## Risk + Rollback

A delayed reply could commit into a new session. Invalidate old requests and use the bounded fallback where worker creation is unavailable.

## Evidence

- [x] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [x] Hold a worker result behind a test signal. Confirm that the page processes a UI action before release, then check the result against 500.
- [x] Reset mid-task, deliver the late reply and inspect the new session. Run offline without workers and verify synchronous compiled exports still work.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work` 0f50dbd timed out waiting for two worker replies. After the adapter change, `python3 web/build.py` and `python3 tests/task_browser.py` passed in offline Chromium 156. Verified actual returned values 100 and 400, UI input while held, one A, one increment, reset, teardown, stale reply and both startup fallback paths.
- Lesson 52 walks the transaction. Review test, executor and evidence separately. Synchronous exports retain cooperative scheduling. Browser tests here establish isolated workers and UI progress, with no timing claim about core execution.

## Check for Understanding

1. What dictionary and payload data cross the worker boundary?
2. What does replay save and what does it recompute?
3. Why does the cell read 4 after multiple attempts?
4. How could a worker startup failure satisfy a weak final-value test?
5. Which generation and identity checks protect a reset session?
