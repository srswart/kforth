---
advance:
  id: "ADV-WEB-019"
  title: "Reopen locked libraries in the offline playground"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "packages", "hosts", "repl"]
  started_at: "2026-12-19T13:10:00Z"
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

[Phase 19](../../../../docs/roadmap.md#phase-19) · [Design reference](../../../../docs/tech-direction/repl-contract.md#project-libraries) · Follows [ADV-CORE-012](ADV-CORE-012.md)

Prove that the same source package can be shared by two projects across the CLI and the browser.

## Behavioral Change

Open a verified bundle locally, inspect the selected modules, run or compile either example and export a project that the CLI can reopen.

Make the locked selection explicit in Libraries. Verify the supplied lock and bundle together before swapping the editor contents. Keep the live console independent until Run succeeds. Show why restoring an edited dependency requires the original bytes while a caller can change without repinning.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Surface package identities and errors in the editor. Reuse the bounded reader and preserve the previous working project until the new one validates.
- [ ] Round-trip the two `examples/library` consumers between terminal and standalone playground in `tests/browser.py`. Compare locks and exports on a clean offline host.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A failed import could mix new files with old definitions. Activate the complete graph atomically and restore the previous attachments on failure.

## Evidence

- [ ] Verify `combined(4) = 20` and `difference(4) = 4` in the browser REPL and downloaded modules. Check the returned bundles against the CLI lock offline.
- [ ] Reject a damaged package and a missing dependency while preserving a previously saved token. Confirm an edited dependency invalidates any compiled artifact.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Why can two projects sharing the same three libraries produce different values from 4?
2. Which library data should `web/engine.js` supply to both compilation and interactive execution?
3. How could a partial import leave a token referring to the wrong word?
4. How would you verify that reopening a bundle on another laptop needs no package server?
