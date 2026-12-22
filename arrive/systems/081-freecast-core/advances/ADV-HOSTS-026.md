---
advance:
  id: "ADV-HOSTS-026"
  title: "Qualify arithmetic and loop improvements against the baseline"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "arm64", "linux", "backend"]
  started_at: "2026-12-22T09:18:05.417806+00:00"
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
  facets: ["performance", "quality"]
  work_products: ["performance_harness"]
  status: planned
---

## Objective

Each targeted scalar kernel has a production-code timing and instruction comparison against the previous level-one build and same-host Rust.

Depends on [ADV-BACKEND-028](ADV-BACKEND-028.md). [Design and acceptance protocol](../../../../docs/tech-direction/native-loop-efficiency.md)

## Planned outcome

Use the frozen sources in bench/kf and the paired protocol in the technical direction. Preserve a baseline compiler at 5b924b3 and stage artifacts independently. Capture baseline, individual changes and cumulative results for the four kernels, including sieve as a regression control.

## Acceptance and evidence

Run tests/bench/optimization.py, native_registers.py, native_growth.py and bench/shared_optimization.py. Verify exact outputs, trap sites, independent C status/result, pressure and bounded growth. Record five or more measurements, paired spread, artifact bytes, peak RSS and build latency. Separate ARM hardware, ARM VM and x86 emulation or hardware.

## Risk and rollback

Noise or checksum failure can hide regressions. Keep the raw observations, rerun ambiguous pairs and retain level zero as the default.

## Check for Understanding

1. Which denominator measures progress since the baseline, and which determines the 2.50 release threshold?
2. Why must all four checksums match before comparing medians?
3. How can the executed Mandelbrot loop be distinguished from unused emitted word bodies?
4. What can an emulated x86 run establish about GCD registers and what timing claim still needs hardware?
