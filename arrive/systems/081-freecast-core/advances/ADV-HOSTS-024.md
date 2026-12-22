---
advance:
  id: "ADV-HOSTS-024"
  title: "Measure the shared transforms and immediates on each route"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "backend", "arm64", "linux", "web"]
  started_at: "2026-12-22T05:31:06.254766+00:00"
  implementation_completed_at: "2026-12-22T06:52:56.571518+00:00"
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
  mode: evaluation
  facets: [performance]
  work_products: [performance_harness]
  status: complete
---

## Objective

The shared optimization stage receives an independent correctness and performance verdict for each target.

Depends on [ADV-BACKEND-025](ADV-BACKEND-025.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Implementation

The strict comparison builds each direct level and its Rust-backed reference cold and warm, rotates execution order, checks each result, and retains individual timings, executable sizes, fingerprints and paired ratios. Native qualification uses a separate 5× ceiling on each of four kernels. The Wasm comparison uses one Node engine. x86-64 runs under emulation on this laptop.

## Acceptance and evidence

Read the per-route report for checksum and performance verdicts, the same-engine regression, emulation limits, and the resource, worker and downstream scorer controls. A process that exits successfully with an incorrect integer is recorded as a wrong checksum. Both measured ARM64 targets missed the xorshift gate. Level zero stays the default. [Measurements and commands](../../../../docs/evaluations/shared-optimization.md) · [Exercise and worked trace](../../../../docs/learning/shared-optimization.md)

## Risk and rollback

Keep level one opt-in and identify the kernel and target that missed a gate.

## Check for Understanding

1. Use the xorshift rows to compute level one divided by the same-host Rust median. Does this target pass all four gates?
2. Which fields in `bench/shared_optimization.py` connect a timed sample to the executable and source that produced it?
3. Explain what the deliberately wrong integer proves even if the process finishes first.
4. Compare the Wasm GCD medians. Why would an arithmetic checksum alone miss this regression?
5. What additional machine is required before the x86-64 results can support a hardware throughput decision?
