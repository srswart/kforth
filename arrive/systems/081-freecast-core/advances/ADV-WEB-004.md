---
advance:
  id: "ADV-WEB-004"
  title: "Show committed images in the mobile playground"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "repl", "hosts"]
  started_at: "2026-12-17T16:56:07.461728835+00:00"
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

Let someone try a live image pipeline from a phone without an account for image storage or a server-side image processor. See the [Phase 5 contract](../../../../docs/tech-direction/image-resources.md).

## Behavioral Change

A starter works offline. A file picker can push a local PNG or JPEG into the current session. The canvas follows the highest committed image, including after an error or drop.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-WEB-004.
- [ ] Add the starter and instructions in `web/editor.js` and the guide. Explain the distinction between a fresh editor Run and a console command.
- [ ] Add an accessible canvas and local picker to the responsive playground. Keep the console and inspector reachable at phone widths.
- [ ] Bound input before transfer, close decoder resources and ignore late results after reset, a newer choice or another session change. Preserve the original image if selection fails.
- [ ] Render only after commit. Include the feature in both the static site and the standalone HTML from `web/build.py`.

## Bug Fixes

None recorded.

## Risk + Rollback

A late decode could overwrite a new session. Accidental uploads would break the local-only model.

Remove the picker and preview while keeping the console, the sample image words and the binary adapter testable independently.

## Evidence

- [ ] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [ ] Use generated images and Playwright to check first-pixel values, contrast between the sample and the result, error recovery, reset during decode and invalid files.
- [ ] Check desktop and touch layouts, no image network requests, offline HTML and no horizontal overflow at 390 px. Record any real-device checks separately from emulation.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- What keeps an old file selection from arriving after reset?
- Why can a scalar remain above the displayed image and how can the user reveal a different owner?
