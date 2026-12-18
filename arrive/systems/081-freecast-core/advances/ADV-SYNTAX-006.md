---
advance:
  id: "ADV-SYNTAX-006"
  title: "Compute named constants with the isolated evaluator"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "checker", "repl", "core"]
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

[Phase 10](../../../../docs/roadmap.md#phase-10) · [Design proposal](../../../../docs/tech-direction/compile-time-programming.md) · Depends on [ADV-HOSTS-004](ADV-HOSTS-004.md)

Let a staged expression supply the value of a constant without exposing the runtime stack.

## Behavioral Change

An earlier constant can participate in another constant and in a template argument.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-SYNTAX-006.
- [ ] Extend bracket syntax in src/syntax. Preserve the existing literal and make forms.
- [ ] Reuse purity, diagnostics, cache and rollback from src/checker/stage.rs.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

An invalid candidate could consume the next prompt’s budget. Remove the computed declaration branch if rollback fails.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Compare a computed answer with 42 and inspect the emitted literal.
- [ ] Reject a forward reference, a second result, a hidden effect and exhausted shared fuel.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. When does the product run?
2. Which stack supplies its arguments?
3. Where does a failed operation point?
4. Can a false branch hide output?
