---
advance:
  id: "ADV-RUNTIME-002"
  title: "Execute image operations with bounded rollback"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "bindings", "checker"]
  started_at: "2026-12-17T16:56:07.461728835+00:00"
  implementation_completed_at: 2026-12-18T00:57:59.388016114Z
  review_time_estimate_minutes: 28
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 11
  risk_flags: []
  evidence: [tidy:preparatory, tdd:red-green, tests:unit]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: applied
    tdd:
      status: applied
  status: complete
---

## Objective

Use the reviewed library from the interpreter while preserving the previous committed pixels. See the [Phase 5 contract](../../../../docs/tech-direction/image-resources.md).

## Behavioral Change

Checked calls move owners. Explicit clone creates independent pixels. Reads borrow the existing buffer and a tentative write detaches shared storage on demand.

## Planned Implementation Tasks

- [x] Confirm the feature branch for ADV-RUNTIME-002.
- [x] Add an image value to `src/runtime/` and execute the checked binding IDs with the existing local slot model.
- [x] Charge creation, deep clones, copy-on-write copies and filter passes before doing work. Keep the text and instruction counters independent.
- [x] Return a recoverable error for bad coordinates or a spent budget. Exercise moves through a user word, alias conflicts and release of all temporary values.

## Bug Fixes

None recorded.

## Risk + Rollback

Mutating shared backing storage can change the saved stack before a command commits.

Turn off interpreter image dispatch and return a clear unsupported-operation diagnostic while keeping the checker and compiler usable.

## Evidence

- [x] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [x] Prove byte-for-byte isolation after an invert followed by a failing pixel read. Check that a read causes no pixel clone and the first write detaches only when required.
- [x] Check exact budget boundaries, repeated drops, explicit clone independence, alpha preservation and regression coverage for String.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Separated text accounting, then verified the missing image value and counter failed the new runtime tests. All six runtime tests passed after implementation, alongside workspace regression tests and Clippy.
- Image reads share the session snapshot. Tests compare allocation identity, exercise both write modes, exhaust work before a clone and verify last-owner release with weak handles.

## Check for Understanding

- Why does the first filter on a saved owner charge two buffers of work?
- What survives a failed pixel read after a tentative filter?
