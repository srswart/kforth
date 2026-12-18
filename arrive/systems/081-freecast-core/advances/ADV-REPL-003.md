---
advance:
  id: "ADV-REPL-003"
  title: "Keep owned images across successful prompts"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "runtime", "checker", "bindings", "core"]
  started_at: "2026-12-17T16:56:07.461728835+00:00"
  implementation_completed_at: 2026-12-18T00:58:53.443450149Z
  review_time_estimate_minutes: 28
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 11
  risk_flags: ["public_api"]
  evidence: [tdd:red-green, tests:integration]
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

Make an image a persistent session value and keep failed imports or evaluations atomic. See the [Phase 5 contract](../../../../docs/tech-direction/image-resources.md).

## Behavioral Change

Both REPLs can inspect an image summary, apply later words and retain the previous image and dictionary on error. A host can push validated RGBA into its own session.

## Planned Implementation Tasks

- [x] Confirm the feature branch for ADV-REPL-003.
- [x] Add a typed session entry point for validated image input and a read-only view of the highest committed image in `src/repl/`.
- [x] Check retained pixel and stack limits before committing either definitions or values. Reject host input during an unfinished definition without discarding the pending text.
- [x] Keep terminal output and dictionary help concise. Apply the existing clear, reset and fresh Run semantics to all resource owners.

## Bug Fixes

None recorded.

## Risk + Rollback

A failed editor run could replace the dictionary or expose temporary pixels to the host.

Disable the session entry points and refuse image submissions before execution. Retain the existing session tests.

## Evidence

- [x] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [x] Pipe the demo through the terminal and verify 77 then 178. Check the surviving stack and word list after a failed mutation plus a new definition.
- [x] Test two isolated sessions, two stacked images, scalar values above an image, over-limit input, clear, reset and failed or successful replacement runs.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- New integration tests initially failed on missing Session::preview. Eight session and three terminal tests now pass. Clippy passed across all workspace targets.
- The terminal printed 77 then 178 and rejected the tentative word. Session tests also compare all saved bytes, repeat the two-owner boundary and cover pending text and fresh runs.

## Check for Understanding

- Why is a host import rejected while the console is waiting for a terminator?
- Which stack element supplies the preview after a shared read?
