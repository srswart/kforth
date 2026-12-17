---
advance:
  id: "ADV-REPL-003"
  title: "Keep owned images across successful prompts"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "runtime", "checker", "bindings", "core"]
  started_at: "2026-12-17T16:56:07.461728835+00:00"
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

Make an image a persistent session value and keep failed imports or evaluations atomic. See the [Phase 5 contract](../../../../docs/tech-direction/image-resources.md).

## Behavioral Change

Both REPLs can inspect an image summary, apply later words and retain the previous image and dictionary on error. A host can push validated RGBA into its own session.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-REPL-003.
- [ ] Add a typed session entry point for validated image input and a read-only view of the highest committed image in `src/repl/`.
- [ ] Check retained pixel and stack limits before committing either definitions or values. Reject host input during an unfinished definition without discarding the pending text.
- [ ] Keep terminal output and dictionary help concise. Apply the existing clear, reset and fresh Run semantics to all resource owners.

## Bug Fixes

None recorded.

## Risk + Rollback

A failed editor run could replace the dictionary or expose temporary pixels to the host.

Disable the session entry points and refuse image submissions before execution. Retain the existing session tests.

## Evidence

- [ ] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [ ] Pipe the demo through the terminal and verify 77 then 178. Check the surviving stack and word list after a failed mutation plus a new definition.
- [ ] Test two isolated sessions, two stacked images, scalar values above an image, over-limit input, clear, reset and failed or successful replacement runs.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- Which stack entry supplies the preview after a pixel read?
- Where do validation and execution finish before the dictionary is changed?
