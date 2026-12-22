---
advance:
  id: "ADV-BACKEND-025"
  title: "Inline bounded words with depth and call-site provenance"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker"]
  started_at: "2026-12-22T05:31:06.245956+00:00"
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

Small direct calls can be inlined without changing hidden stack depth, diagnostics or indirect targets.

Depends on [ADV-BACKEND-024](ADV-BACKEND-024.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Implementation

The inliner bounds the fully expanded scalar subtree to 64 units per site and reserves from 4,096 units per module. It allocates fresh local IDs, translates checked control edges, and adds the caller’s data prefix to nested instructions. Original call markers preserve the call charge and cancellation poll. Contracts, resource effects, typed dispatch and worker starts stay out of line. Original word IDs remain available for quotes, probes, exports and worker entries.

## Acceptance and evidence

The nested depth fixture returns 12. The portable records control distinguishes the 73 and 37 targets and rejects substitution. The boundary runner compares contract and call bytes through two calls. The doubling-tree test limits growth across multiple words. The evidence includes clean/warm builds and linked bytes for each optimization level. [Measurements and commands](../../../../docs/evaluations/shared-optimization.md) · [Exercise and worked trace](../../../../docs/learning/shared-optimization.md)

## Risk and rollback

Set the threshold to zero or lower the expansion cap when size, cost or diagnostics regress.

## Check for Understanding

1. Follow the saved return-stack item in `tests/fixtures/direct-depth.kf`. Which values contribute to the nested data depth?
2. What would happen to the 37 branch if a direct call and a quoted target shared one assumed destination?
3. In `src/optimizer/inline.rs`, where does a jump to the end of an inlined word land relative to its result transfer?
4. Why does the doubling-tree test account for the whole subtree before expansion?
5. Predict the location of a failed precondition through two callers. Which eligible bodies are excluded to preserve it?
