---
advance:
  id: "ADV-HOSTS-027"
  title: "Isolate Buffer costs in the sieve workload"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "runtime", "arm64", "linux"]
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

The sieve profile identifies a reproducible source of overhead and supplies an adopt-or-defer decision for one candidate.

Depends on [ADV-HOSTS-026](ADV-HOSTS-026.md). [Design and acceptance protocol](../../../../docs/tech-direction/native-loop-efficiency.md)

## Planned outcome

Time clear, mark and tally in direct and Rust builds. Compare instrumented and uninstrumented totals. Use matched controls for byte reads, writes, owner lookup, first shared write versus later unique writes, and cell access in tally. Preserve the calculation and compare separate variants with one factor varied at a time.

## Acceptance and evidence

Publish replayable harness commands, input hashes, verified phase outputs or state and the whole checksum 2354940. Exercise both untouched and written bytes and reject an intentionally skipped write. Compare a candidate with the ordinary helper on the full workload. If attribution or gain is inconclusive, record the evidence and close the decision as deferred.

## Risk and rollback

Timers can inhibit Rust inlining and alter the measured program. Compare its result and total with the ordinary build; retain all samples and disclose that effect.

## Check for Understanding

1. Which sieve phase consumed most direct time and which had the largest direct/Rust ratio?
2. Why do 63.7 million marking writes alone fail to identify the expensive operation?
3. How would a shared Buffer on its first write change the measurement?
4. How could a phase timer or an unobserved store distort the result, and which control exposes it?
