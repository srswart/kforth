---
advance:
  id: "ADV-ARM64-012"
  title: "Audit the full portable vocabulary on Apple Silicon"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "hosts", "checker"]
  started_at: "2026-12-21T17:46:34.272628+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: evaluation
  facets: [quality]
  work_products: [test_automation]
  status: planned
---

## Objective

Every portable word supported by either Wasm emitter has a named ARM fixture and a result or failure oracle, with explicit decisions for differing host limits.

Depends on [ADV-ARM64-003](ADV-ARM64-003.md), [ADV-ARM64-006](ADV-ARM64-006.md), [ADV-ARM64-007](ADV-ARM64-007.md), [ADV-ARM64-008](ADV-ARM64-008.md), [ADV-ARM64-009](ADV-ARM64-009.md), [ADV-ARM64-010](ADV-ARM64-010.md), [ADV-ARM64-011](ADV-ARM64-011.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Evaluation procedure

- [ ] Derive the inventory from checked operations, builtins, binding inventory and existing host cases. Include metaprogramming, specialization and failure-side ownership observations.
- [ ] Run differential cases against Rust-backed native and both Wasm routes; identify host-only features and document the selected native behavior where routes differ.

## Acceptance and evidence

Check the matrix against src/checker/coverage.rs and tests/hosts.py. Remove one portable fixture and require the audit to identify it. Fail the phase for missing portable coverage, wrong outputs or an unexplained divergence. Publish counts, revisions and unresolved host-only cases.

## Risk and rollback

Keep the experimental target opt-in and retain per-feature diagnostics while gaps remain.

## Check for Understanding

1. Which inventory establishes the denominator?
2. What observation catches a word that only type-checks?
3. How is a host-only UI word recorded?
4. How does the omission control prove a missing row is visible?
