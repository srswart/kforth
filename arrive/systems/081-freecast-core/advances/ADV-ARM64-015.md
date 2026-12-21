---
advance:
  id: "ADV-ARM64-015"
  title: "Measure performance and decide release qualification"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "hosts", "core"]
  started_at: "2026-12-21T17:46:34.292255+00:00"
  implementation_completed_at: "2026-12-21T19:00:58.644159+00:00"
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
  facets: [performance]
  work_products: [performance_harness]
  status: complete
---

## Objective

A release decision states the qualified features, OS range, residual issues and measured performance against Rust-backed native.

Depends on [ADV-ARM64-013](ADV-ARM64-013.md), [ADV-ARM64-014](ADV-ARM64-014.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Evaluation procedure

- [x] Freeze revisions, SDK, input digests, batch sizes, repetitions, resource settings and independent output checks. Measure cold and warm builds, startup, in-process throughput, peak RSS, and artifact and kit size.
- [x] Summarize the four gates and the portable inventory. Retain native as default and limit the opt-in delivery decision to the observed host.

## Acceptance and evidence

The release run retained 360 observations across three workloads and two backends. ARM direct produced smaller executables and shorter cold builds. Rust-backed native had shorter unchanged rebuilds and higher steady throughput. The only tested OS was 27.3. [Measurements and release decision](../../../../docs/evaluations/arm64-delivery.md) · [Frozen plan](../../../evidence/arm64-delivery/plan.json) · [All samples](../../../evidence/arm64-delivery/samples.json)

## Risk and rollback

Keep native as the default; qualify only demonstrated platforms and features. Re-run affected gates after archive, ABI or SDK changes.

## Check for Understanding

1. In [the benchmark](../../../../tests/arm64_macos/performance.py), what differs between each empty-output build, its immediate repeat and a machine with cold filesystem caches?
2. Why could subtracting the durations of two separately launched bowling commands yield a negative value? Where does the [timed host](../../../../tests/arm64_macos/throughput.c) start and stop its clock?
3. A changed handler returns status 200 and the correct reply length but a wrong score digit. Trace the per-game checks and predict whether this result can enter the timing table.
4. If the workload changes from frequent clean builds to long-running scoring, which two columns in the [results](../../../../docs/evaluations/arm64-delivery.md) would change your choice of target? Which evidence would a move to macOS 13 require?
