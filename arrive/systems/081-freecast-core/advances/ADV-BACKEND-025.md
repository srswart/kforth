---
advance:
  id: "ADV-BACKEND-025"
  title: "Inline bounded words with depth and call-site provenance"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker"]
  started_at: "2026-12-22T05:31:06.245956+00:00"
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

Small direct calls can be inlined without changing hidden stack depth, diagnostics or indirect targets.

Depends on [ADV-BACKEND-024](ADV-BACKEND-024.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Inline eligible checked bodies bottom-up, remapping value IDs, branch/loop edges, call charges and nested prefix_len. Keep callable versions for exports, quotation/execute targets, worker trampolines and probes. Preserve cancellation sites and currently reported call locations. Bound per-site growth and whole-module expansion.

## Acceptance and evidence

Compare a stack prefix through nested calls using depth, both quotation targets returning 73/37, a contract fault through two calls, a quoted worker and a program that duplicates inlinable call trees. Record before/after bytes, build time and original step trace along each branch.

## Risk and rollback

Set the threshold to zero or lower the expansion cap when size, cost or diagnostics regress.

## Check for Understanding

1. Which hidden depth does the inner call see?
2. Why must a quoted callee retain an entry after direct inlining?
3. Where should a failed contract point after two calls are folded together?
4. How can an acyclic call graph produce excessive code growth?
