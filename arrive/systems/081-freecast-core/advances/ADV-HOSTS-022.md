---
advance:
  id: "ADV-HOSTS-022"
  title: "Freeze the benchmark inputs and make failures visible"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "backend"]
  started_at: "2026-12-22T05:31:06.163296+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 45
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

A benchmark verdict can be reproduced and a bad build or answer fails the automated run.

Depends on [ADV-HOSTS-007](ADV-HOSTS-007.md) · [ADV-LINUX-014](ADV-LINUX-014.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Adopt the supplied bench sources and original result files with provenance. Preserve the existing human-readable exploration mode. Add a strict mode with per-sample records for settings, revisions, checksums, elapsed time, failures, timeouts and missing references. Repeat the parallel case and interleave paired settings. Reuse tests/perf for engine-hosted Wasm and a WASI runner for WASI commands.

## Acceptance and evidence

Run all four independent checksums. Require a nonzero strict exit for a wrong integer, empty output, failed build, timeout and a missing required target. As a red control today, run KFORTH=/usr/bin/false python3 bench/run.py --runs 1 --no-python xorshift. Retain the three supplied host files and separately label the private high-limit single samples.

## Risk and rollback

An unavailable native reference leaves the direct/native ratio pending on that host.

## Check for Understanding

1. Which observation proves the broken compiler ran no benchmark?
2. Which two compiled variants isolate the cost of finite metering?
3. What should the report retain after a timeout?
4. Why can the Linux ARM64 baseline supply a checksum but no direct/native ratio?
