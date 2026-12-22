---
advance:
  id: "ADV-HOSTS-024"
  title: "Measure the shared transforms and immediates on each route"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "backend", "arm64", "linux", "web"]
  started_at: "2026-12-22T05:31:06.254766+00:00"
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
  mode: evaluation
  facets: [performance]
  work_products: [performance_harness]
  status: planned
---

## Objective

The shared optimization stage receives an independent correctness and performance verdict for each target.

Depends on [ADV-BACKEND-025](ADV-BACKEND-025.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Use the strict harness at levels zero and one and the same-host Rust reference. Run the direct Wasm inventory in the same engine against Rust-backed Wasm. Record before/after distributions, warm and clean builds, artifact bytes and paired ratios. Include resource, scorer and worker examples alongside the four kernels.

## Acceptance and evidence

Require all four exact checksums and the full differential suite at each level. Target direct/Rust-native ≤5.0 for each sequential kernel per native target. Check a deliberately wrong result is rejected even when its timing is faster. Record missing references or noisy data explicitly.

## Risk and rollback

Keep level one opt-in and identify the kernel and target that missed a gate.

## Check for Understanding

1. Can three passing kernels hide a slow fourth?
2. What proves a faster build actually ran the optimized artifact?
3. How would a spill-heavy buffer workload alter an arithmetic-only conclusion?
4. Which same-engine baseline applies to direct Wasm?
