---
advance:
  id: "ADV-BINDINGS-001"
  title: "Bind a portable Rust image library to a fixed vocabulary"
  system: "081-freecast-core"
  primary_component: "bindings"
  components: ["bindings", "core", "syntax", "checker", "backend"]
  started_at: "2026-12-17T16:56:07.461728835+00:00"
  implementation_completed_at: 2026-12-18T00:53:48.229517615Z
  review_time_estimate_minutes: 92
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 47
  risk_flags: ["new_dependency"]
  evidence: [tdd:red-green, tests:unit]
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

Prove that one small Rust library can expose useful operations to both execution paths. See the [Phase 5 contract](../../../../docs/tech-direction/image-resources.md).

## Behavioral Change

A dependency-free local crate constructs validated RGBA8 images, reads pixels and applies deterministic filters. A static binding table describes the six new words.

## Planned Implementation Tasks

- [x] Confirm the feature branch for ADV-BINDINGS-001.
- [x] Create `crates/kforth-image/` and add the local path dependency to the root package and lockfile.
- [x] Check dimensions, byte counts and coordinates before allocation or access. Implement the sample, weighted grayscale and RGB inversion with alpha preserved.
- [x] In `src/bindings/`, declare each word’s name, operation ID, typed inputs, outputs, ownership effect and help. Expose only the reviewed operations.
- [x] Keep the library source usable as a module in a generated offline program. Keep browser APIs outside it.

## Bug Fixes

None recorded.

## Risk + Rollback

Different rounding rules could give each host a different image.

Remove the local dependency and registration together. Existing v0.2 programs have no dependency on the library.

## Evidence

- [x] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [x] Verify the four quadrants, red values 255, 77 and 178, non-square indexing, unchanged alpha and invalid buffers against hand-calculated results.
- [x] Build the crate for native, wasm32-unknown-unknown and wasm32-wasip1. Reject duplicate binding names and any unregistered operation.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- The first pixel tests failed to import Image. The new local crate passes the three byte, validation and indexing tests and builds for both Wasm targets. Native workspace tests also verified unique operation and word registrations.
- Introduced resource tags alongside the static descriptors so the type table can distinguish image and string references before accepting new source.

## Check for Understanding

- Why does Image::byte_len validate both dimensions before multiplying?
- How does Binding::effect keep the displayed signature aligned with the input types?
