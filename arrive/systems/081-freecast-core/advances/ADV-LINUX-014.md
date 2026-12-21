---
advance:
  id: "ADV-LINUX-014"
  title: "Measure Linux performance and decide release per target"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "core", "hosts"]
  started_at: "2026-12-21T19:14:26.806883+00:00"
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

Make an independent opt-in release or deferral decision for each GNU/Linux target from behavioral, compatibility and same-host performance evidence.

Depends on [ADV-LINUX-013](ADV-LINUX-013.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Evaluation procedure

Adapt the existing delivery harness for Linux timing and RSS units. Freeze revisions, CPU features, distro/kernel/glibc, toolchain, power/worker settings, batch sizes, repeats and output checks before sampling. Compare each direct emitter with Rust-backed native on the same native hardware.

## Acceptance and evidence

Measure clean and unchanged builds, launch-to-result, warmed in-process throughput, peak RSS in bytes, executable, archive, installed CLI and kit size. Use matching arithmetic, resource and bowling inputs and verify every result before accepting samples. Report distributions, baseline floors and open issues per CPU. Missing native evidence leaves that architecture pending.

## Risk and rollback

Keep native as the default. Limit the release decision to the tested hosts and rerun affected gates after changes to the ABI, SDK-equivalent sysroot or compiler.

## Check for Understanding

1. Why do ARM-versus-x86 timings from different machines fail to isolate an emitter?
2. Where does the warmed scorer timer start?
3. How do you convert the Linux memory measurement to the units reported?
4. What would justify qualifying one architecture and deferring the other?
