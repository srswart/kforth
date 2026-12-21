---
advance:
  id: "ADV-LINUX-009"
  title: "Preserve contracts, laws and worker transfers on Linux"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "runtime", "checker", "hosts"]
  started_at: "2026-12-21T19:14:26.774395+00:00"
  implementation_completed_at: "2026-12-21T19:37:40.386861+00:00"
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

Give compiled assertions, seeded laws, tasks and channels the native outcomes, diagnostics and cleanup behavior on both Linux targets.

Depends on [ADV-LINUX-008](ADV-LINUX-008.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Behavioral change

Wire contract instrumentation and worker entry trampolines into each emitter. Carry caller locations and resource budgets through joins and receives. Exercise inline and threaded execution, shared limits, failures, cancellation and result ordering.

## Acceptance and evidence

Reuse the seeded contract/law corpus with --contracts=off/trap and worker permits 0/2. Force each of two workers to finish first, observe real overlap on separate workers and check the same submission-order result (-300). A failing worker must retain its clause location and release transferred owners.

## Risk and rollback

Withhold worker or instrumented contract support for the affected target if failure state or delivery order differs.

## Observed result

Compiled contracts and laws passed at the host boundary. The worker test forced each completion order and observed -300 in both. Worker errors kept their clause and call location across join, close and receive, with zero and two permits. [Qualification and reproduction](../../../../docs/evaluations/linux-native-direct.md)

## Check for Understanding

Use [src/backend/arm64_macos/workers.rs](../../../../src/backend/arm64_macos/workers.rs) and the linked evidence.

1. Predict the difference when worker 20 completes before worker 10 in the difference fixture.
2. Trace the seventh spawn argument from the x86 caller to its C helper. Which stack adjustment preserves alignment?
3. Where should the diagnostic point if the worker precondition fails and the parent closes the channel?
4. What would a serial-only test miss about resource ownership and delivery order?
