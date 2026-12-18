---
advance:
  id: "ADV-WEB-011"
  title: "Teach and verify compile-time programming on five paths"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "hosts", "repl", "core"]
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

[Phase 10](../../../../docs/roadmap.md#phase-10) · [Design proposal](../../../../docs/tech-direction/compile-time-programming.md) · Depends on [ADV-CHECKER-013](ADV-CHECKER-013.md)

Make the new syntax inspectable and runnable in the browser and terminal.

## Behavioral Change

A portable example combines staged values, captured code and compiler words.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-WEB-011.
- [ ] Add an editor example and help. Verify mobile and offline use, typed diagnostics and rollback.
- [ ] Extend both host suites, roadmap, contracts, learning materials and public exercises.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Matching engines can share a checker defect. Withhold the example if independent answers disagree.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Compare independently calculated results in native, WASI, browser Wasm and both REPLs.
- [ ] Exercise a broken specialization, verify recovery and test the offline touch layout.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What does the example leave?
2. Why use asymmetric inputs?
3. Which error location is useful?
4. How can a failed edit preserve a token?
