---
advance:
  id: "ADV-WEB-013"
  title: "Draw graphics from checked event data"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "bindings", "repl", "hosts", "core", "runtime", "syntax", "backend", "checker"]
  started_at: "2026-12-18T15:52:42.017335220+00:00"
  implementation_completed_at: 2026-12-19T08:12:08.286529494Z
  review_time_estimate_minutes: 148
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 78
  risk_flags: ["public_api"]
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

[Phase 13](../../../../docs/roadmap.md#phase-13) · [Browser boundary](../../../../docs/tech-direction/repl-contract.md#browser-boundary) · Follows [ADV-WEB-012](ADV-WEB-012.md)

Use kforth calculations to draw into a browser canvas and make the result respond to input.

## Behavioral Change

A portable word computes a position. A browser handler draws a marker there and updates the label from the same committed state.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-WEB-013.
- [x] Separate coordinate calculations from drawing commands. Define bounds and a clear failure policy for the canvas and label.
- [x] Exercise pointer or touch input at different display sizes. Bound work per event and reset the drawing state with the session.
- [x] Teach how to check coordinates independently of the picture, using a runnable example and an out-of-bounds case.

## Bug Fixes

None recorded.

## Risk + Rollback

Drawing before a handler completes can leave the picture ahead of the session. Stage commands until validation succeeds and retain the last valid frame on failure.

## Evidence

- [x] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [x] Check coordinate math on the portable paths. In the browser compare expected pixels at asymmetric coordinates before and after input.
- [x] Reject an invalid draw without a partial frame. Check reset, repeated events and touch input at a narrow viewport.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work` the tests at 22540a3 first failed on the missing Point event and missing Moving marker example. Rust now passes all six UI tests. The desktop and 320-pixel touch profiles verified 0, 171, 172, 79, 287 and 0 by reading actual canvas pixels, the label and storage. The handler that staged a valid draw before an invalid one preserved cell 3 and its frame. Reset emptied the pixel buffer.
- The shared grid module gave 171 in native and WASI builds, and 171, 79, 3, 7 and 0 through browser Wasm exports and both REPLs. `python3 tests/hosts.py` and `python3 tests/browser.py` both passed. The full browser run exposed a dictionary-dependent size check. Comparing the complete expected snapshot now isolates image payload changes. Arrow keys and an additional 390-pixel layout were also checked offline.
- The frozen Rust workspace passed in debug and release, along with formatting and Clippy for all targets and the Wasm adapter. All four lessons and eight new public practice items were exercised in offline Chromium, including the negative cases. Malformed point data was rejected. No physical phone was tested.
- Review the test contract at 22540a3, the checked instructions and portable library at bc7f575, the browser adapter at 1f65c0f, input and image checks at 4f7d29d and teaching material at 9eb7fa3. These separate commits let a reviewer follow the public API across the host boundary. To roll back the canvas, remove the point event and marker example together with the new view fields. Keep the earlier click counter.

## Check for Understanding

1. Why does swapping (3, 7) to (7, 3) pass type checking, and what label and lit cell would each produce?
2. How does a tap reach the handler, and how could a two-pixel CSS border affect a tap near the edge?
3. Why must the first valid marker in failed_pointer_events_preserve_the_last_complete_frame stay invisible?
4. How could you run the same grid calculation on WASI without compiling the browser handler or duplicating its arithmetic?
5. How could the controls vocabulary trip a pixel-transfer test, and which fields should actually change after an image import?
