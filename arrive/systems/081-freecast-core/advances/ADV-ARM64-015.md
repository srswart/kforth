---
advance:
  id: "ADV-ARM64-015"
  title: "Measure performance and decide release qualification"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "hosts", "core"]
  started_at: "2026-12-21T17:46:34.292255+00:00"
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
  facets: [performance]
  work_products: [performance_harness]
  status: planned
---

## Objective

A release decision states the qualified features, OS range, residual issues and measured performance against Rust-backed native.

Depends on [ADV-ARM64-013](ADV-ARM64-013.md), [ADV-ARM64-014](ADV-ARM64-014.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Evaluation procedure

- [ ] Measure cold and warm build latency, executable startup, steady-state throughput, peak memory, executable bytes and compiler/kit size on the same Mac. Freeze revisions, SDK, inputs, repetitions and output checks before timing.
- [ ] Summarize the four phase gates, full portable-word inventory, installation/OS evidence and release-safety findings. Record whether to ship opt-in, defer or address specific gaps.

## Acceptance and evidence

Use identical arithmetic, resource and bowling workloads; check outputs before benchmarking. Separate build/link, startup and execution times. Report repeat distributions and limits of the environment. A changed result invalidates its timing sample; missing OS or safety evidence limits qualification.

## Risk and rollback

Keep native as the default; qualify only demonstrated platforms and features. Re-run affected gates after archive, ABI or SDK changes.

## Check for Understanding

1. Which compile steps belong in cold build time?
2. How do you isolate startup from scorer throughput?
3. Why measure the installed compiler as well as the emitted executable?
4. Which missing result prevents an otherwise fast build from qualifying?
