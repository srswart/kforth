---
advance:
  id: "ADV-HOSTS-022"
  title: "Freeze the benchmark inputs and make failures visible"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "backend"]
  started_at: "2026-12-22T05:31:06.163296+00:00"
  implementation_completed_at: "2026-12-22T05:46:17.883446+00:00"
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

A benchmark verdict can be reproduced and a bad build or answer fails the automated run.

Depends on [ADV-HOSTS-007](ADV-HOSTS-007.md) · [ADV-LINUX-014](ADV-LINUX-014.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Implementation

The supplied suite and host reports are frozen at `b8a81d3`. Strict mode records a verdict per build and invocation, requires every requested target and reference, and exits 1 on failure. Parallel rounds alternate zero and two permits. Engine-hosted modules use the existing V8 loader and WASI uses Wasmtime.

## Acceptance and evidence

All four checksums matched in both 24-sample Apple Silicon runs. Tests distinguish missing tools and builds, nonzero exits, timeouts, malformed output and wrong integers. The public two-task run records the four expected budget faults. The historical high-limit timings remain separate. [Results, commands and raw observations](../../../../docs/evaluations/budget-controls.md) · [Exercise and answers](../../../../docs/learning/budget-policy.md)

## Risk and rollback

Exploration remains available with the original exit behavior. A missing native reference leaves the same-host ratio open. Keep the frozen inputs and raw failures if the runner changes.

## Check for Understanding

1. In `bench/run.py`, which build and sample records appear when `KFORTH=/usr/bin/false` runs xorshift? Predict both CLI exit statuses.
2. A command prints 42 and exits 0. Walk through `sample` and identify the two JSON fields that explain the verdict.
3. Two direct workers exhaust the shared budget at different source bytes across runs. Which observations must still agree before comparing timings?
4. Trace the first two paired rounds in `run_group`. What gets recorded if the zero-permit run times out in the first round?
5. Which two builds would isolate charging in Mandelbrot? Why can the frozen Linux ARM64 report alone supply no direct/native ratio?
