---
advance:
  id: "ADV-ARM64-011"
  title: "Preserve task and channel behavior on native workers"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "runtime", "hosts"]
  started_at: "2026-12-21T17:46:34.266326+00:00"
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

Typed task handles and capacity-one channels preserve order, ownership, cancellation and scoped cleanup, including when native workers overlap.

Depends on [ADV-ARM64-007](ADV-ARM64-007.md), [ADV-ARM64-008](ADV-ARM64-008.md), [ADV-ARM64-005](ADV-ARM64-005.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Behavioral change

Workers use the existing native scheduler and shared budget. A worker receives transferable values and a private context. Channels use the shared capacity-one pipe and resolve worker failures on receipt or closure.

## Planned implementation tasks

- [x] Reuse native scheduling and limit accounting. Transfer owned payloads across the assembly boundary through explicit runtime calls. Honor inline execution with zero worker permits.
- [x] Exercise normal, failed and cancelled scopes, worker or channel limits and ordered effects. Verify actual thread overlap using a synchronized test control.

## Acceptance and evidence

The task and channel commands returned 500 and 221714. Both forced completion orders returned −300 on distinct threads. Limits, failed deliveries, cancellation, and both permit settings passed. [Qualification and reproduction](../../../../docs/evaluations/arm64-parity.md) · [Exercise and worked answers](../../../../docs/learning/arm64-parity.md)

## Risk and rollback

Retain the qualified inline path if threaded behavior fails and report that restriction. Preserve cleanup for abandoned work.

## Check for Understanding

1. Trace a nested record into [a worker payload](../../../../crates/kforth-arm64-runtime/src/workers.rs). Which bytes count against the shared transfer budget?
2. In [the synchronized control](../../../../tests/arm64_macos/order.c), what would happen if both jobs ran inline? Which observation confirms distinct workers?
3. Predict the result of subtracting the jobs by handle after the second square finishes first. How would a completion-order bug appear?
4. When a worker fails its precondition, how can join, receive and receiver close all report the clause after the worker context is gone?
