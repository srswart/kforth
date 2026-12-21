---
advance:
  id: "ADV-ARM64-012"
  title: "Audit the full portable vocabulary on Apple Silicon"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "hosts", "checker"]
  started_at: "2026-12-21T17:46:34.272628+00:00"
  implementation_completed_at: "2026-12-21T18:42:03.777415+00:00"
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["automation:controls", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: evaluation
  facets: [quality]
  work_products: [test_automation]
  status: complete
---

## Objective

Every portable word supported by either Wasm emitter has a named ARM fixture and a result or failure oracle, with explicit decisions for differing host limits.

Depends on [ADV-ARM64-003](ADV-ARM64-003.md), [ADV-ARM64-006](ADV-ARM64-006.md), [ADV-ARM64-007](ADV-ARM64-007.md), [ADV-ARM64-008](ADV-ARM64-008.md), [ADV-ARM64-009](ADV-ARM64-009.md), [ADV-ARM64-010](ADV-ARM64-010.md), [ADV-ARM64-011](ADV-ARM64-011.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Behavioral change

The four-route gate derives its cases from the existing host inventory. It compares public command and export observations and traces actual ARM instruction sites for every portable runtime builtin spelling and binding.

## Evaluation procedure

- [x] Derive the inventory from checked operations, builtins, binding inventory and existing host cases. Include metaprogramming, specialization and failure-side ownership observations.
- [x] Run differential cases against Rust-backed native and both Wasm routes; identify host-only features and document the selected native behavior where routes differ.

## Acceptance and evidence

The 71 command roots and 604 export calls passed their route-specific oracles. The full gate identified a removed fixture, rejected a swapped-field and wrong-target mutant, and reproduced the checked spelling matrix. [Qualification and reproduction](../../../../docs/evaluations/arm64-parity.md) · [Exercise and worked answers](../../../../docs/learning/arm64-parity.md)

## Risk and rollback

Keep the experimental target opt-in and retain per-feature diagnostics while gaps remain.

## Check for Understanding

1. Which entries in [the checker inventory](../../../../src/checker/coverage.rs) expand in the frontend, and which require a browser UI?
2. How does [the test dictionary](../../../../tests/arm64_macos/dictionaries.rs) distinguish a checked word in an uncalled body from a word that ran?
3. Remove the record case in [the audit](../../../../tests/arm64_macos/parity.py). Which independent inventory still knows its name?
4. How would you add a portable binding with a host-specific limit and show both the result at the boundary and the saved state after crossing it?
