---
advance:
  id: "ADV-WEB-003"
  title: "Transfer image pixels across the Wasm session boundary"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "repl", "bindings"]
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

Give the browser a bounded way to pass local pixels into Wasm and a safe way to read committed pixels. See the [Phase 5 contract](../../../../docs/tech-direction/image-resources.md).

## Behavioral Change

The JavaScript connection can push a local RGBA buffer and read an independent preview. Existing submission replies carry only summaries and small image metadata.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-WEB-003.
- [ ] Add bounded input storage and checked width, height and length validation to `src/web/mod.rs`. Validate before allocating or indexing in Rust.
- [ ] Extend `web/engine.js` with image import and preview operations. Reacquire views after calls that can grow memory and copy the returned bytes before the next request.
- [ ] Keep the compiled integer ABI separate. Ensure an empty stack, clear and reset remove any prior preview.

## Bug Fixes

None recorded.

## Risk + Rollback

Memory growth can invalidate a typed array. Publishing a pointer or reusing a view across requests could display wrong bytes.

Disable the image bridge and remove its JavaScript methods as a unit. Leave submit, run and inspect available.

## Evidence

- [ ] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [ ] Round-trip a non-square synthetic image, force memory growth and verify old copied bytes remain stable. Reject a bad length or dimension before changing the session.
- [ ] Check independent instances, no pixels in JSON, the existing text size limit and no stale preview after owner release.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- When must the adapter rebuild a JavaScript memory view?
- Which test would catch a pixel transfer that replaced an image before validation?
