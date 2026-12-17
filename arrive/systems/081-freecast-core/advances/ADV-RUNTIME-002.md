---
advance:
  id: "ADV-RUNTIME-002"
  title: "Execute image operations with bounded rollback"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "bindings", "checker"]
  started_at: "2026-12-17T16:56:07.461728835+00:00"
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
  status: planned
---

## Objective

Use the reviewed library from the interpreter while preserving the previous committed pixels. See the [Phase 5 contract](../../../../docs/tech-direction/image-resources.md).

## Behavioral Change

Checked calls move owners. Explicit clone creates independent pixels. Reads borrow the existing buffer and a tentative write detaches shared storage on demand.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-RUNTIME-002.
- [ ] Add an image value to `src/runtime/` and execute the checked binding IDs with the existing local slot model.
- [ ] Charge creation, deep clones, copy-on-write copies and filter passes before doing work. Keep the text and instruction counters independent.
- [ ] Return a recoverable error for bad coordinates or a spent budget. Exercise moves through a user word, alias conflicts and release of all temporary values.

## Bug Fixes

None recorded.

## Risk + Rollback

Mutating shared backing storage can change the saved stack before a command commits.

Turn off interpreter image dispatch and return a clear unsupported-operation diagnostic while keeping the checker and compiler usable.

## Evidence

- [ ] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [ ] Prove byte-for-byte isolation after an invert followed by a failing pixel read. Check that a read causes no pixel clone and the first write detaches only when required.
- [ ] Check exact budget boundaries, repeated drops, explicit clone independence, alpha preservation and regression coverage for String.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- When must a move-returning filter detach storage even though it owns its input?
- Which limit stops a short sequence of very expensive image operations?
