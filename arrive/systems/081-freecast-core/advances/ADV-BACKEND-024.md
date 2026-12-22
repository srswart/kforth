---
advance:
  id: "ADV-BACKEND-024"
  title: "Remove scalar shuffles and unused total operations"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker"]
  started_at: "2026-12-22T05:31:06.238171+00:00"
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

Direct emitters can omit redundant i32 copies while preserving path costs, traps and ownership.

Depends on [ADV-BACKEND-023](ADV-BACKEND-023.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Restrict aliasing to checked scalar values across data/return-stack operations. Preserve simultaneous loop and branch copies and live prefixes. Remove only unused pure, total operations. Track source charges even when the last physical instruction in a block disappears.

## Acceptance and evidence

Trace 3 7 swap - and unequal loop-carried values. Compare both levels after a return-stack round trip, an empty optimized block, a discarded zero division and a moved buffer. Verify owner consumption on each path, steps, trap order and output. Inspect which copies each backend already omits.

## Risk and rollback

Retain the original operations when alias or lifetime facts are incomplete.

## Check for Understanding

1. Which stack value survives 3 7 swap -?
2. Why does removing a discarded divide change an outcome?
3. How does an empty optimized block still consume steps?
4. What fails if simultaneous copies are emitted in the wrong order?
