---
advance:
  id: "ADV-CHECKER-013"
  title: "Emit bounded instruction sequences from compiler words"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "backend", "repl", "runtime"]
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

[Phase 10](../../../../docs/roadmap.md#phase-10) · [Design proposal](../../../../docs/tech-direction/compile-time-programming.md) · Depends on [ADV-CORE-009](ADV-CORE-009.md)

Provide a restricted way to insert checked instructions without adding runtime frames.

## Behavioral Change

An earlier compiler word expands in a definition. It cannot be called as an ordinary word.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CHECKER-013.
- [ ] Add compiler: with explicit literal and postpone operations. Resolve references at definition time.
- [ ] Validate each use, enforce code size and expansion depth and reject compiler access from staging and direct execution.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

An unbounded recipe could exhaust memory while checking. Remove the compiler declaration if expansion exceeds the dictionary limits.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Inspect generated operations and compare the result with a handwritten sequence.
- [ ] Verify rejection of malformed recipes, recursive expansion and borrowed moves.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which part runs now?
2. Where does postpone resolve?
3. What blocks recursive expansion?
4. How do new value IDs affect an owner?
