---
advance:
  id: "ADV-BACKEND-021"
  title: "Charge straight-line paths while preserving the first failure"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "checker", "arm64", "linux"]
  started_at: "2026-12-22T05:31:06.198266+00:00"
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

Compiled finite execution pays one common-path charge for a run of checked instructions and preserves its logical steps.

Depends on [ADV-RUNTIME-014](ADV-RUNTIME-014.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Give original instructions unit weights and build per-path charge groups for Rust, direct Wasm and native-direct. Record executed control markers and nested calls. Preserve interpreter/debugger single stepping. Provide an exact insufficient-budget path and barriers for effects, worker operations, traps and host observations. Do not rerun already executed effects.

## Acceptance and evidence

Run 1 0 / 99 + with three available steps and verify division fails first. Repeat with two steps, a conditional, an empty arm, BEGIN visited once, both loop exits, a call and a rollback followed by success. Match the current steps(9999) and one-more(9999) controls and retain charge counts at opt level zero.

## Risk and rollback

Switch a failing backend to exact ticking until the failing trace matches.

## Check for Understanding

1. Which token can run with exactly three steps in the division example?
2. Why does refunding a failed whole-block charge leave a diagnostic problem?
3. Where does a back-edge resume relative to BEGIN?
4. How could replay emit a byte twice?
