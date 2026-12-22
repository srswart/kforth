---
advance:
  id: "ADV-HOSTS-028"
  title: "Requalify native loop performance and per-target defaults"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "arm64", "linux", "backend", "runtime"]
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
  facets: ["performance", "security", "quality"]
  work_products: ["performance_harness"]
  status: planned
---

## Objective

Each direct target receives a release decision supported by production measurements, correctness evidence and documented hardware limits.

Depends on [ADV-RUNTIME-016](ADV-RUNTIME-016.md), [ADV-HOSTS-026](ADV-HOSTS-026.md). [Design and acceptance protocol](../../../../docs/tech-direction/native-loop-efficiency.md)

## Planned outcome

Replay the baseline release matrix, phase controls and downstream scorer with both levels. Include independent ABI and installation checks and deliberate failures. Record which specialization was adopted or deferred and publish per-target defaults with the raw observations.

## Acceptance and evidence

Require the per-kernel 2.50 ceiling, finite/unlimited 1.30 ceiling and two-worker/inline 0.65 ceiling where applicable for promotion. Cover spills, division traps, resource bounds, rollback and compiled-test isolation. Repeat browser parity and matched Wasm timing as separate regression controls. Record native x86 timing and macOS 13 execution only if actually run.

## Risk and rollback

Averaging kernels masks regressions and shared-host noise can obscure small changes. Keep opt=1 explicitly selectable and defer any unqualified promotion.

## Check for Understanding

1. Which two ARM64 kernels missed the previous release ceiling?
2. Why could a passing four-kernel run still leave the default at zero?
3. Which rollback and ABI checks would expose a numerically correct but unsafe fast path?
4. How should the release decision describe emulation, a missing deployment host or a deferred Buffer change?
