---
advance:
  id: "ADV-WEB-016"
  title: "Connect editor revisions to compile diagnostics"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "syntax"]
  started_at: "2026-12-19T13:08:22Z"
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

[Phase 17](../../../../docs/roadmap.md#phase-17) · [Design reference](../../../../docs/tech-direction/repl-contract.md#project-libraries) · Follows [ADV-WEB-015](ADV-WEB-015.md)

Let a learner compile the active project, identify a failing file and correct it without losing the current session.

## Behavioral Change

A separate Compile action reports progress, exact root or library locations and the revision that produced a result.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Exercise unsaved edits in `web/editor.js`, including an emoji before an error and a related loan location in another line.
- [ ] Assign one revision to root and attachments in `web/app.js`. Link errors to their source and invalidate the previous result on edit, reset or project change.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A slow reply could label newer source as valid. Discard obsolete requests and leave existing Run and console actions available.

## Evidence

- [ ] Build a valid program, introduce an error in a library, navigate to the highlighted source and recover on editing. Check keyboard access and narrow layouts.
- [ ] Complete two builds in reverse order. Confirm an outdated success cannot enable execution or download after an edit.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. If a file changes from `3 4 +` to `3 4 *`, which result may the editor still offer as current?
2. Which actions in `web/app.js` should invalidate a compile even when the root source stays unchanged?
3. How could counting UTF-8 bytes as editor columns move a highlight past its token?
4. How would you test a diagnostic with a primary location and a separate loan origin?
