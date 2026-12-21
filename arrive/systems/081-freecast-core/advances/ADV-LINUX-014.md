---
advance:
  id: "ADV-LINUX-014"
  title: "Measure Linux performance and decide release per target"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "core", "hosts"]
  started_at: "2026-12-21T19:14:26.806883+00:00"
  implementation_completed_at: "2026-12-21T19:37:40.388112+00:00"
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

Make an independent opt-in release or deferral decision for each GNU/Linux target from behavioral, compatibility and same-host performance evidence.

Depends on [ADV-LINUX-013](ADV-LINUX-013.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Evaluation procedure

Adapt the existing delivery harness for Linux timing and RSS units. Freeze revisions, CPU features, distro/kernel/glibc, toolchain, power/worker settings, batch sizes, repeats and output checks before sampling. Compare each direct emitter with Rust-backed native on the same native hardware.

## Acceptance and evidence

Measure clean and unchanged builds, launch-to-result, warmed in-process throughput, peak RSS in bytes, executable, archive, installed CLI and kit size. Use matching arithmetic, resource and bowling inputs and verify every result before accepting samples. Report distributions, baseline floors and open issues per CPU. Missing native evidence leaves that architecture pending.

## Risk and rollback

Keep native as the default. Limit the release decision to the tested hosts and rerun affected gates after changes to the ABI, SDK-equivalent sysroot or compiler.

## Observed result

The frozen ARM64 same-host comparison supports an opt-in release on the tested Debian userspace. The release decision for x86-64 is deferred until a matching native machine runs the qualification and timing suite. The default target stays Rust-backed native. [Qualification and reproduction](../../../../docs/evaluations/linux-native-direct.md)

## Check for Understanding

Use [tests/arm64_macos/performance.py](../../../../tests/arm64_macos/performance.py) and the linked evidence.

1. Why can a clean direct build win while the unchanged Rust build finishes first?
2. Trace a timed bowling batch from warmup through the byte and count checks. Which overheads are included?
3. Convert a GNU time maximum-RSS reading of 1,300 KiB to the bytes stored in the evidence.
4. Which measurements and host observations would let you make an independent x86-64 release decision?
