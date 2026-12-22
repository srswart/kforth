---
advance:
  id: "ADV-RUNTIME-015"
  title: "Account for worker-local step allowances across task exits"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "backend", "arm64", "linux"]
  started_at: "2026-12-22T05:31:06.206537+00:00"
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

Large finite jobs use worker-local allowance while one submission owns the total and cancellation state.

Depends on [ADV-BACKEND-021](ADV-BACKEND-021.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Use exact reservations through 100,000, test 4,096-step refills above it, and eliminate shared counter writes for unlimited steps. Track parent and worker allowances independently of live handles. Reclaim unused credits after normal return, cancellation, startup failure and unwind. Define the behavior of a refill larger than the lease and how exact mode deals with outstanding credits. Any early-exhaustion policy needs a separately documented bound.

## Acceptance and evidence

Force both completion orders at limits 99,999, 100,000 and 100,001, plus lease−1, lease and lease+1 workloads. Force a nearly empty shared pool with credit held by another worker. Verify conservation and absence of overspend, duplicate refunds or a wait cycle on join. Record shared updates for finite and unlimited modes and repeat with zero permits.

## Risk and rollback

Keep the exact shared path available when the large-limit policy or worker cleanup cannot be verified.

## Check for Understanding

1. Who owns unused credit during an inline call?
2. How can a refill fail with steps still available in the submission?
3. What should happen when a block costs 4,097 steps?
4. Which two observations reveal a double refund?
