---
advance:
  id: "ADV-CHECKER-012"
  title: "Bind named integers to checked template slots"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "runtime", "repl", "backend"]
  started_at: "2026-12-18T14:58:22.450992285+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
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

[Phase 10](../../../../docs/roadmap.md#phase-10) · [Design proposal](../../../../docs/tech-direction/compile-time-programming.md) · Depends on [ADV-SYNTAX-006](ADV-SYNTAX-006.md)

Extend one placeholder to a fixed list of immutable captures while preserving existing defining words.

## Behavioral Change

An affine transform takes scale and offset from the staged stack in declaration order.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CHECKER-012.
- [ ] Parse captures( and scoped param names. Check types, cardinality and use.
- [ ] Evaluate the staged vector once. Specialize by slot, retain names in see and preserve integer shorthand.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Reversing the stack silently swaps the coefficients. Keep legacy single-argument templates available.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Generate independent transforms and compare with handwritten arithmetic.
- [ ] Reject unknown, missing, duplicated and borrowed captures.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which slot gets the top cell?
2. When are values copied?
3. Why reject a String?
4. What input would hide a reversed binding?
