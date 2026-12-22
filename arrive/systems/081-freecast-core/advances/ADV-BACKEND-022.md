---
advance:
  id: "ADV-BACKEND-022"
  title: "Introduce an identity optimization level and differential validator"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "core", "hosts"]
  started_at: "2026-12-22T05:31:06.222617+00:00"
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

Both optimization levels can be compared through public build and compiled-test paths before any transformation ships.

Depends on [ADV-HOSTS-023](ADV-HOSTS-023.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Construct a checked lowering copy in src/optimizer with stable roots, logical charge sites and source provenance. Add proposed --opt=0|1 to direct builds and compiled tests, including file/project/bundle selection. Specify flag handling on interpreter and Rust routes. Keep the source checker, REPL/debugger and generated Rust as references. Isolate cached artifacts by level, limits, target and contracts.

## Acceptance and evidence

Compare both levels on command/probe/export entry points, laws, contracts and persistent state. Check status, output bytes, committed state, trap kind, available source/call locations and path-specific steps and resource work. Run the validator in debug builds and tests after each transform. Corrupt a branch target, value definition/dominance, owner flow or charge site and require validation failure.

## Risk and rollback

Level zero remains the default. Fail closed on an invalid lowering copy.

## Check for Understanding

1. Which words should an interactive debugger show?
2. How could an identical cached artifact give a false A/B pass?
3. Why can valid branch indices still point to an undefined value?
4. How does a trap followed by a good probe expose stale state?
