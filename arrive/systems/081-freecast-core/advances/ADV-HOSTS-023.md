---
advance:
  id: "ADV-HOSTS-023"
  title: "Qualify command budgets and native worker scaling"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "runtime", "backend", "web", "arm64", "linux"]
  started_at: "2026-12-22T05:31:06.214437+00:00"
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

The budget phase ends with bounded-host parity, command completion and a measured worker decision per host.

Depends on [ADV-RUNTIME-015](ADV-RUNTIME-015.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Compare the same parallel Mandelbrot command at a sufficient finite budget and unlimited with zero permits. Compare zero and two permits on the identical artifact separately for finite and unlimited. Use the two-band sequential version as a separate scheduler control. Repeat the public host boundaries and publish run conditions.

## Acceptance and evidence

Require 96849353 on native, WASI and matching native-direct targets. Re-run tests/tasks.rs, tests/debug.rs, test/law and Wasm export boundaries. Aim for finite/unlimited ≤1.30 and two-worker/inline ≤0.65 on two free cores for threaded backends. Record sample distributions, rejected cases and any unqualified target. Test an incorrect checksum and a missed cancellation.

## Risk and rollback

Retain the exact bounded implementation on a failing host. Record an inconclusive speed result if a matched reference or two cores are unavailable.

## Check for Understanding

1. What denominator isolates step counting?
2. Why does a single-threaded Wasm host have no native scaling verdict?
3. How can the command succeed while a hosted budget regresses?
4. What must be recorded before interpreting a ratio of 0.64?
