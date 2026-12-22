---
advance:
  id: "ADV-HOSTS-026"
  title: "Qualify arithmetic and loop improvements against the baseline"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "arm64", "linux", "backend"]
  started_at: "2026-12-22T09:18:05.417806+00:00"
  implementation_completed_at: "2026-12-22T09:47:03.941392+00:00"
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
  facets: ["performance", "quality"]
  work_products: ["performance_harness"]
  status: complete
---

## Objective

Each targeted scalar kernel has a production-code timing and instruction comparison against the previous level-one build and same-host Rust.

Depends on [ADV-BACKEND-028](ADV-BACKEND-028.md). [Design and acceptance protocol](../../../../docs/tech-direction/native-loop-efficiency.md)

## Implementation

The native gate builds each compiler in its own directory, records its digest, verifies warmups and interleaves baseline, intermediate stages, final, level zero and Rust. The evaluation records per-host decisions, controls, instruction evidence and outstanding qualifications.

## Acceptance and evidence

Both ARM hosts passed the three scalar thresholds. Sieve exceeded 2.50× on both. A six-pair repeat found no consistent sieve improvement. Both worker ratios passed, while finite charging missed 1.30×. Emulated x86-64 passed functional controls. Level one remains opt-in. [Measurements and reproduction](../../../../docs/evaluations/native-loop-efficiency.md) · [Runnable lesson](../../../../docs/learning/native-loops.md)

## Risk and rollback

Noise or checksum failure can hide regressions. Keep the raw observations, rerun ambiguous pairs and retain level zero as the default.

## Check for Understanding

1. For macOS Mandelbrot, calculate progress since baseline from 568 and 304 ms, then calculate its release ratio using 188 ms. Why are both comparisons needed?
2. The two xorshift stages print the same checksum after publishing different bytes. How could one build directory invalidate a timing series, and which regression detects it?
3. Starting at the linked Mandelbrot entry, which call chain identifies the measured pixel loop, and why does counting division instructions across the executable give a different answer?
4. What do the emulated x86 register sentinel and damaged restore establish? Which timing decision still requires native x86-64 hardware?
