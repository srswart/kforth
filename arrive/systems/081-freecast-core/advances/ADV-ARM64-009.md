---
advance:
  id: "ADV-ARM64-009"
  title: "Call the portable bindings through checked native helpers"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "bindings", "runtime"]
  started_at: "2026-12-21T17:46:34.253604+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 45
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

Portable image and checksum words return the same values as the existing target under the selected native work policy.

Depends on [ADV-ARM64-007](ADV-ARM64-007.md), [ADV-ARM64-008](ADV-ARM64-008.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Planned implementation tasks

- [ ] Expose reviewed binding helpers through the native context, with distinct scalar and handle arguments. Reuse image processing and checksum implementations.
- [ ] Inventory host-specific UI calls separately and retain diagnostics when a required host is absent. Record existing host-specific meter differences.

## Acceptance and evidence

Compare tests/fixtures/direct-bindings.kf (255178) and binding-work.kf with the native baseline. Use a non-symmetric pixel coordinate and an out-of-bounds read to distinguish transposed coordinates from bounds failure. Verify cleanup on both paths.

## Risk and rollback

Disable individual binding entry points if their ABI or lifetime differs. Keep the pure integer route available.

## Check for Understanding

1. Which inputs are handles in the pixel helper?
2. Why choose a non-symmetric coordinate?
3. When does the bounds failure become a kforth diagnostic?
4. What does a terminal command need before it can supply a canvas?
