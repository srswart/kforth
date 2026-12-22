---
advance:
  id: "ADV-BACKEND-026"
  title: "Specialize direct calls and fuse single-use branches"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "arm64", "linux"]
  started_at: "2026-12-22T05:31:06.278519+00:00"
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

Eligible direct native calls avoid argument shuffling and eligible branches consume comparisons directly.

Depends on [ADV-ARM64-016](ADV-ARM64-016.md) · [ADV-LINUX-015](ADV-LINUX-015.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Introduce E3 as an internal scalar calling convention behind the stable C/memory ABI. Specify status, result, hidden depth, stack arguments and clobbers, and document fallback for unsupported shapes. Introduce E4 independently for single-use comparisons feeding IF or LoopTest. Preserve fuel and poll sites and keep multi-use flags materialized as 0 or −1.

## Acceptance and evidence

Cross-call specialized and fallback entries in both directions. Compare ABI sentinels, direct/indirect calls, probe and worker entry, nested traps and wide argument lists. Exercise signed/unsigned comparisons, both branch outcomes and a flag that survives the branch. Inspect target assembly for each optimization separately.

## Risk and rollback

Keep independent switches in the test harness so either fast path can fall back to existing lowering.

## Check for Understanding

1. Where does a private callee return a failure status?
2. Which entry must a quoted worker use?
3. When does IF still need its comparison flag as an integer?
4. Which edge does UNTIL take for a true flag?
