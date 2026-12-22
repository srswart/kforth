---
advance:
  id: "ADV-BACKEND-022"
  title: "Introduce an identity optimization level and differential validator"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "core", "hosts"]
  started_at: "2026-12-22T05:31:06.222617+00:00"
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

Both optimization levels can be compared through public build and compiled-test paths before any transformation ships.

Depends on [ADV-HOSTS-023](ADV-HOSTS-023.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Implementation

Direct builds and compiled probes now accept `--opt=0|1` for files, projects and trusted bundles. Explicit levels require a direct target. The identity lowering copies a checked word and records the original word ID, instruction index, span, poll kind and grouped charge. The direct Wasm and native emitters use that copy. Output directories distinguish levels, finite limits and trapping contracts.

## Acceptance and evidence

The public boundary runner compares status, output and exact diagnostic bytes. The portable inventory exercises persistent exports, law replay and rollback. The debug validator compares operands and effects against the original definitions. Mutating a branch, substituting a later ID, reusing an owner or changing a charge is rejected by the optimizer tests. [Measurements and commands](../../../../docs/evaluations/shared-optimization.md) · [Exercise and worked trace](../../../../docs/learning/shared-optimization.md)

## Risk and rollback

Level zero remains the default. Fail closed on an invalid lowering copy.

## Check for Understanding

1. Trace the two artifacts produced by building one file with `--opt=0` and `--opt=1 --steps=8` in `src/driver/build/mod.rs`. Which paths can share a lock?
2. In `src/optimizer/inline.rs`, how is a relocated branch tied back to its original target?
3. Why is the true arm’s later scalar a bad substitute for the conditional input in the corruption test even though both are integers?
4. Walk from a failing export to a subsequent good call on the same store. Which status, output and committed values should the comparison inspect?
