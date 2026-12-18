---
advance:
  id: "ADV-WEB-007"
  title: "Demonstrate guarded division and branch diagnostics in the playground"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "hosts", "repl", "checker", "runtime", "backend", "core"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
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
  status: in_progress
---

## Objective

[Phase 6C](../../../../docs/roadmap.md#phase-6c) · [Conditional design](../../../../docs/tech-direction/phase-6.md#6c--conditional-execution-with-ownership-checking) · Depends on [ADV-RUNTIME-004](ADV-RUNTIME-004.md) and [ADV-BACKEND-003](ADV-BACKEND-003.md)

Make conditionals discoverable in the browser editor and compare observable behavior across all five execution paths.

## Behavioral Change

A learner can run a guarded calculation, enter it over several lines, inspect its definition and see an ownership error without losing prior results.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-WEB-007.
- [ ] Add a starter, control-word highlighting, continuation feedback and guide text to `web/`. Keep comments and literals independent of block matching.
- [ ] Add a checked example in `examples/` and shared cases in `tests/hosts.py` and `tests/browser.py`. Include branch-specific resource behavior.
- [ ] Publish a trace of flag consumption and the two exits in `docs/learning/`. Pair a prediction exercise with an invalid ownership example and separate answers.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Testing only positive divisors can miss a reversed or eagerly evaluated guard. Remove the starter and guide entry while retaining the compiler and regression fixtures.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Run the proposed body `dup 0= IF drop 0 ELSE 100 swap / THEN` on 0, 4 and −5. Require 0, 25 and −20 respectively on all five paths.
- [ ] Deliberately reverse the arms and show that the tests fail. Compare bad-join diagnostics, continued input, reset and rollback in the terminal and offline touch playground.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What are the two possible stacks just before `THEN` for inputs 0 and 4?
2. How would `tests/hosts.py` distinguish a skipped trap from an unconditional division?
3. What should `tests/browser.py` inspect after an ownership error in a new definition?
4. How would you adapt the guard to protect a pixel read while retaining the image?
