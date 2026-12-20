---
advance:
  id: "ADV-TOOLING-004"
  title: "Support source breakpoints through the Debug Adapter Protocol"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "runtime", "core", "checker", "repl"]
  started_at: "2026-12-19T13:11:00Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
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

[Phase 20](../../../../docs/roadmap.md#phase-20) · [Design reference](../../../../docs/tech-direction/repl-contract.md#execution-and-rollback) · Follows [ADV-RUNTIME-009](ADV-RUNTIME-009.md)

Connect a standard debugger client to an explicitly launched checked interpreter session.

## Behavioral Change

Set breakpoints, continue, step, inspect variables and stop a session. Unsupported native or compiled Wasm debugging requests receive a clear response.

Predict what a client should see on three visits to the same source line in `guard.kf`. Try reusing a reference from the first stop. Show how to preserve source identity when the file or a library changes during a stop.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Implement a local Debug Adapter Protocol transport with initialization, launch, breakpoint verification, stop events, frames, scopes and bounded variable references.
- [ ] Bind breakpoints to the loaded source revision. Map stack views and errors to the interpreter. Invalidate handles on resume and terminate cleanly on disconnect.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A stale handle could reveal an unrelated frame. Give each stop a distinct lifetime and disable mutation and arbitrary evaluation.

## Evidence

- [ ] Replay a launch against `examples/guard.kf`. Stop in `share`, verify the argument, step over the zero case, resume and observe the final result 5.
- [ ] Reject a non-executable breakpoint or report its relocation. Exercise a trap, stale reference, changed source and disconnect during a paused update.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which arguments reach `share` on successive stops and which invocation avoids division?
2. How should a breakpoint in a library map back through the workspace revision to an interpreter stop?
3. Why must a variable reference expire after continuing even when the same line is reached again?
4. How could a client display a trapped call's tentative state while preserving rollback?
