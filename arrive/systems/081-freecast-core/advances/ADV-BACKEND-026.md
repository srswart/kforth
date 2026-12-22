---
advance:
  id: "ADV-BACKEND-026"
  title: "Specialize direct calls and fuse single-use branches"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "arm64", "linux"]
  started_at: "2026-12-22T05:31:06.278519+00:00"
  implementation_completed_at: "2026-12-22T08:04:36.707135+00:00"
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

Eligible direct native calls avoid argument shuffling and eligible branches consume comparisons directly.

Depends on [ADV-ARM64-016](ADV-ARM64-016.md) · [ADV-LINUX-015](ADV-LINUX-015.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Implementation

Small direct calls with at most two i32 arguments and one i32 result use a private register entry. The public adapter, wide calls, probes, quoted execution and workers keep the versioned memory interface. A private call carries caller depth and context, tests status on return and publishes a result only on success. A total comparison can feed an adjacent IF or loop test directly when the flag has one use and the branch has no alternate entry. Both logical charge sites survive.

## Acceptance and evidence

The independent assembly generator selects the call and branch switches in all four combinations and checks the emitted forms. The C caller crosses wide and narrow entries in both directions, checks hidden depth, signed and unsigned order, both branch outcomes, a retained integer flag and failing result slots. [Four-way controls](../../../../tests/bench/native_registers.rs) · [Mac observations](../../../evidence/native-optimization/macos-registers.json)

## Risk and rollback

Keep independent switches in the test harness so either fast path can fall back to existing lowering.

## Check for Understanding

1. Predict both results of mixed-entries for incoming depths zero and ten. Which register carries that depth on each ISA?
2. Walk the success and failure paths of calls.rs::adapter. When is the public result pointer written?
3. Why do signed-route and unsigned-route choose opposite arms for −1 and 1? Compare the predicates in branches.rs.
4. Trace −1 shared-flag. What observable result would be lost by consuming its only physical flag at IF?
5. Transfer the fast path to a quoted worker. Which entry must it target, and which logical poll or charge would a rewrite still owe?

[Runnable exercise and worked trace](../../../../docs/learning/native-optimization.md)
