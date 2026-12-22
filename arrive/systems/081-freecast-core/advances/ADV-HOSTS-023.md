---
advance:
  id: "ADV-HOSTS-023"
  title: "Qualify command budgets and native worker scaling"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "runtime", "backend", "web", "arm64", "linux"]
  started_at: "2026-12-22T05:31:06.214437+00:00"
  implementation_completed_at: "2026-12-22T06:14:50.108936+00:00"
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

The budget phase ends with bounded-host parity, command completion and a measured worker decision per host.

Depends on [ADV-RUNTIME-015](ADV-RUNTIME-015.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Qualify correctness and measure worker scaling

The paired benchmark compiles a sequential control and two identical-source parallel programs with different budgets. It runs zero and two permits on each threaded artifact and records a warm-up, individually verified timed trials, build identities and checksum verdicts. WASI runs inline. Emulated x86-64 supplies functional evidence.

## Acceptance and evidence

The command matrix covers Rust-native, WASI and all three native-direct targets. Mandelbrot returns 96849353. The finite overhead exceeds the 1.30 target. The report records the observed scaling decisions, hardware limits, wrapper and emitter controls, and the exact test entry points. [Qualification report and commands](../../../../docs/evaluations/command-budgets.md) · [Runnable lesson](../../../../docs/learning/budget-policy.md)

## Risk and rollback

Retain the bounded-host implementation and publish the finite overhead miss. Emulated execution cannot qualify native throughput. Re-run the paired benchmark after a charging change.

## Check for Understanding

1. Which two rows isolate finite charging? Why does using the sequential control as denominator change the question?
2. Why is there no WASI two-worker ratio even when the environment supplies two permits?
3. Which paired export and test probes would catch a command default leaking into the hosted runtime?
4. The finite two-worker/inline ratio is below 0.65 but finite/unlimited exceeds 1.30. Which goal was met in this sample?
5. How would you reproduce the x86-64 functional run and what extra conditions would qualify a native throughput report?
