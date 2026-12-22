---
advance:
  id: "ADV-RUNTIME-013"
  title: "Preserve worker cancellation independently of step charging"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "backend", "arm64", "linux"]
  started_at: "2026-12-22T05:31:06.181084+00:00"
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
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: planned
---

## Objective

A worker can stop and release its owners when instruction counting is disabled.

Depends on [ADV-HOSTS-022](ADV-HOSTS-022.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Separate cancellation polling and submission lifetime from charging in src/runtime/tasks.rs and native worker contexts. Preserve polls at loop back-edges and direct or indirect calls. Keep current public defaults through this advance. Make waiting for cleanup observable with a synchronized worker fixture.

## Acceptance and evidence

With two permits, start a looping worker, wait for worker entry, trigger sibling failure and check bounded termination, retained diagnostic, release and next-submission success. With zero permits use a terminating inline child and verify cleanup and restored TLS. Include a deliberately omitted poll that fails by timeout.

## Risk and rollback

Retain per-instruction polling until the no-counter path passes the cleanup oracle.

## Check for Understanding

1. When does dispatch return a Job with zero permits?
2. Who sets the flag when an outstanding job is dropped?
3. Which loop edge stops a running child after sibling failure?
4. How would a stale cancellation flag affect the next submission?
