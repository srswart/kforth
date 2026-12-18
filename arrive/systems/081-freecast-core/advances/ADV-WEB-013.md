---
advance:
  id: "ADV-WEB-013"
  title: "Draw graphics from checked event data"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "bindings", "repl", "hosts", "core"]
  started_at: "2026-12-18T15:52:42.017335220+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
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

[Phase 13](../../../../docs/roadmap.md#phase-13) · [Browser boundary](../../../../docs/tech-direction/repl-contract.md#browser-boundary) · Follows [ADV-WEB-012](ADV-WEB-012.md)

Use kforth calculations to draw into a browser canvas and make the result respond to input.

## Behavioral Change

A portable word computes a position. A browser handler draws a marker there and updates the label from the same committed state.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-WEB-013.
- [ ] Separate coordinate calculations from drawing commands. Define bounds and a clear failure policy for the canvas and label.
- [ ] Exercise pointer or touch input at different display sizes. Bound work per event and reset the drawing state with the session.
- [ ] Teach how to check coordinates independently of the picture, using a runnable example and an out-of-bounds case.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Drawing before a handler completes can leave the picture ahead of the session. Stage commands until validation succeeds and retain the last valid frame on failure.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] Check coordinate math on the portable paths. In the browser compare expected pixels at asymmetric coordinates before and after input.
- [ ] Reject an invalid draw without a partial frame. Check reset, repeated events and touch input at a narrow viewport.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. Which pixels distinguish the point (3, 7) from an accidental swap to (7, 3)?
2. How does an event travel from a browser coordinate through a checked calculation to a canvas update?
3. If the label changes but the picture stays put after a failed draw, where should publication move?
4. How would you test the same position calculation on WASI without a DOM?
