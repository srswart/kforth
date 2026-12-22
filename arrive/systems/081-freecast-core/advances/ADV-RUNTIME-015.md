---
advance:
  id: "ADV-RUNTIME-015"
  title: "Account for worker-local step allowances across task exits"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "backend", "arm64", "linux"]
  started_at: "2026-12-22T05:31:06.206537+00:00"
  implementation_completed_at: "2026-12-22T06:14:50.108936+00:00"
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
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Large finite jobs use worker-local allowance while one submission owns the total and cancellation state.

Depends on [ADV-BACKEND-021](ADV-BACKEND-021.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Lease and return per-thread credit

Small finite limits reserve exactly the requested charge. Above 100,000 a thread refills in batches of up to 4,096, or exactly the larger outstanding need. Inline work shares the parent account. A worker returns its remaining credit before releasing its permit on return, cancellation and unwind. Launch failure allocates no worker credit.

## Acceptance and evidence

Forced completion orders cover 99,999, 100,000 and 100,001. A parked parent and sibling reach the explicit 8,190 maximum unavailable credits. A 4,097-step group, final partial refill, failed launch and worker unwind are covered. For 4,097 inline unit charges the tests observed 4,097 exact reservations, two large-limit reservations and zero unlimited reservations. [Qualification report and commands](../../../../docs/evaluations/command-budgets.md) · [Runnable lesson](../../../../docs/learning/budget-policy.md)

## Risk and rollback

Large finite commands can exhaust early by at most 4,095 per other active account (parent included, two other accounts maximum). Bounded hosts retain exact accounting. No thread waits for credit from a joining parent.

## Check for Understanding

1. A parent has used one step of a 4,096-step refill. Who owns the rest when its next job runs inline?
2. In the two-parked-account test, how can a unit charge fail while 8,190 steps are unused?
3. What refill is needed for a 4,097-step block with no credit? What if the account already holds two steps?
4. Follow the worker guard and permit through a panic. Which observation distinguishes a lost refund from an extra refund?
5. Predict shared reservations for 4,097 unit charges with limits of 100,000, 100,001 and unlimited.
