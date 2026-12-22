---
advance:
  id: "ADV-BACKEND-024"
  title: "Remove scalar shuffles and unused total operations"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker"]
  started_at: "2026-12-22T05:31:06.238171+00:00"
  implementation_completed_at: "2026-12-22T06:52:56.571518+00:00"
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

Direct emitters can omit redundant i32 copies while preserving path costs, traps and ownership.

Depends on [ADV-BACKEND-023](ADV-BACKEND-023.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Implementation

The scalar pass forwards immutable integer copies, omits dead total computations and protects result slots visible to probes. The emitters already represented swap and return-stack moves by IDs. Level one also removes eligible duplicate and stack-rule copies. Mutable merge homes retain physical transfers. Loop back edges still read every source before writing destinations.

## Acceptance and evidence

The lesson reduces a nine-charge word to one physical literal. Its eight-step run fails at the last addition. The portable inventory covers unequal loop-carried integers, saved values, moved Buffers, text and transfer budgets. A discarded zero division still traps at the original byte. Debug validation checks the surviving roots and effects. [Measurements and commands](../../../../docs/evaluations/shared-optimization.md) · [Exercise and worked trace](../../../../docs/learning/shared-optimization.md)

## Risk and rollback

Retain the original operations when alias or lifetime facts are incomplete.

## Check for Understanding

1. Draw both operand IDs for `3 7 swap -`. What result would reversed subtraction produce?
2. A loop swaps unequal values on its back edge. Which value would a sequential copy overwrite in `src/backend/direct.rs`?
3. Why does `uses` in `src/optimizer/scalar.rs` include uses reached through a back edge before a producer is removed?
4. At a budget of eight in the lesson, which part of the empty physical prefix still costs five steps?
5. Replace an integer with a moved Buffer. Which condition prevents scalar aliasing from duplicating its owner?
