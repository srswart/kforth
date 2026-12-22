---
advance:
  id: "ADV-HOSTS-025"
  title: "Qualify optimizer defaults per target"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "runtime", "backend", "arm64", "linux", "web"]
  started_at: "2026-12-22T05:31:06.286092+00:00"
  implementation_completed_at: "2026-12-22T08:04:36.707135+00:00"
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
  facets: [performance, security, quality]
  work_products: [performance_harness]
  status: complete
---

## Objective

Each direct target has a documented default-level decision, behavioral evidence, defensive checks and a same-host performance report.

Depends on [ADV-BACKEND-026](ADV-BACKEND-026.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Implementation

Qualified level one as an opt-in setting, with a separate release decision for Apple ARM64, GNU/Linux ARM64, GNU/Linux x86-64 and direct Wasm. The release harness captures matched checksums, timings, binary sizes and process peak RSS. Independent C controls check ABI state, while public command, installation, replacement, browser and consumer tests verify observable behavior.

## Acceptance and evidence

Both ARM64 targets miss the 2.5× ceiling on Mandelbrot and sieve and exceed 1.30× for finite metering. Two-worker scaling passes on both. x86-64 hardware timing and physical macOS 13 execution remain open. Direct Wasm shows a GCD regression at level one. [Release report and reproduction](../../../../docs/evaluations/native-optimization.md) · [Qualification summary](../../../evidence/native-optimization/qualification.json) · [Publication observation](../../../evidence/ADV-HOSTS-025.json)

## Risk and rollback

Leave an unqualified target at level zero and preserve --opt=0 for diagnosis or rollback after promotion.

## Check for Understanding

1. Given the four Mac ratios, which kernels block promotion despite the xorshift gain?
2. Use the public scorer and caller controls to distinguish a wrong result, a changed trap and a damaged register.
3. Why must the publication race watch both contract-specific paths? Which incorrect failure conclusion did the original control allow?
4. Use the finite and unlimited zero-permit rows to compute the metering ratio. How would the interpretation change if two permits were used for only one row?
5. An emulated x86 run passes all checksum tests. What still needs measurement on hardware, and how can a user select the prior lowering today?

[Runnable exercise and worked trace](../../../../docs/learning/native-optimization.md)
