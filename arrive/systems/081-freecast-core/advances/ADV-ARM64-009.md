---
advance:
  id: "ADV-ARM64-009"
  title: "Call the portable bindings through checked native helpers"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "bindings", "runtime"]
  started_at: "2026-12-21T17:46:34.253604+00:00"
  implementation_completed_at: "2026-12-21T18:42:03.777415+00:00"
  review_time_estimate_minutes: 45
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["automation:controls", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Portable image and checksum words return the same values as the existing target under the selected native work policy.

Depends on [ADV-ARM64-007](ADV-ARM64-007.md), [ADV-ARM64-008](ADV-ARM64-008.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Behavioral change

The runtime archive includes the shared image implementation and CRC binding. Generated calls resolve image and text handles, pass scalar coordinates, and report bounds failures through the native context.

## Planned implementation tasks

- [x] Expose reviewed binding helpers through the native context, with distinct scalar and handle arguments. Reuse image processing and checksum implementations.
- [x] Inventory host-specific UI calls separately and retain diagnostics when a required host is absent. Record existing host-specific meter differences.

## Acceptance and evidence

The image command returned 255178. Transposed coordinates yielded 149 and 29, an invalid read trapped, and the checksum and native-limit cases passed. [Qualification and reproduction](../../../../docs/evaluations/arm64-parity.md) · [Exercise and worked answers](../../../../docs/learning/arm64-parity.md)

## Risk and rollback

Disable individual binding entry points if their ABI or lifetime differs. Keep the pure integer route available.

## Check for Understanding

1. In [the binding helpers](../../../../crates/kforth-arm64-runtime/src/bindings.rs), which input to red is an owner handle and which two inputs are signed coordinates?
2. Predict the two observed red values when x and y straddle the quadrant boundary in [direct-bindings](../../../../tests/fixtures/direct-bindings.kf). What would testing only (0,0) prove?
3. How could a shared image allocation make the independent clone test fail even if each grayscale pixel is correct?
4. Why does the [host oracle](../../../../tests/hosts.py) expect a different next cell read after 64 copies on direct Wasm and native ARM?
