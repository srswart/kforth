---
advance:
  id: "ADV-WEB-004"
  title: "Show committed images in the mobile playground"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "repl", "hosts"]
  started_at: "2026-12-17T16:56:07.461728835+00:00"
  implementation_completed_at: 2026-12-18T01:06:01.635507255Z
  review_time_estimate_minutes: 49
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 24
  risk_flags: ["concurrency"]
  evidence: [tdd:red-green, tests:e2e]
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

Let someone try a live image pipeline from a phone without an account for image storage or a server-side image processor. See the [Phase 5 contract](../../../../docs/tech-direction/image-resources.md).

## Behavioral Change

A starter works offline. A file picker can push a local PNG or JPEG into the current session. The canvas follows the highest committed image, including after an error or drop.

## Planned Implementation Tasks

- [x] Confirm the feature branch for ADV-WEB-004.
- [x] Add the starter and instructions in `web/editor.js` and the guide. Explain the distinction between a fresh editor Run and a console command.
- [x] Add an accessible canvas and local picker to the responsive playground. Keep the console and inspector reachable at phone widths.
- [x] Bound input before transfer, close decoder resources and ignore late results after reset, a newer choice or another session change. Preserve the original image if selection fails.
- [x] Render only after commit. Include the feature in both the static site and the standalone HTML from `web/build.py`.

## Bug Fixes

None recorded.

## Risk + Rollback

A late decode could overwrite a new session. Accidental uploads would break the local-only model.

Remove the picker and preview while keeping the console, the sample image words and the binary adapter testable independently.

## Evidence

- [x] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [x] Use generated images and Playwright to check first-pixel values, contrast between the sample and the result, error recovery, reset during decode and invalid files.
- [x] Check desktop and touch layouts, no image network requests, offline HTML and no horizontal overflow at 390 px. Record any real-device checks separately from emulation.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Playwright initially timed out waiting for Image studio. Added the starter, a sample shortcut, local PNG and JPEG selection, a committed canvas and four console-backed buttons.
- Desktop and offline 390 px Chromium touch emulation passed. Tested 2048×10 → 1024×5, malformed inputs, reset while decoding, zero requests and pixel rollback. Reviewed desktop and phone-width screenshots. Physical phones were unavailable.
- Two CFUNotes in arrive/evidence/ADV-WEB-004.json record a reset request and a device coverage limit.

## Check for Understanding

- Why does the canvas stay visible under a number but the filter controls become disabled?
- Which state change makes a pending decode stale and where is the bitmap closed?
