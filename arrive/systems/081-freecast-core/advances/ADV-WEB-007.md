---
advance:
  id: "ADV-WEB-007"
  title: "Demonstrate guarded division and branch diagnostics in the playground"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "hosts", "repl", "checker", "runtime", "backend", "core"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T07:47:52.388041108Z
  review_time_estimate_minutes: 102
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 51
  risk_flags: []
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "No preparatory refactor needed for this change."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 6C](../../../../docs/roadmap.md#phase-6c) · [Conditional design](../../../../docs/tech-direction/phase-6.md#6c--conditional-execution-with-ownership-checking) · Depends on [ADV-RUNTIME-004](ADV-RUNTIME-004.md) and [ADV-BACKEND-003](ADV-BACKEND-003.md)

Make conditionals discoverable in the browser editor and compare observable behavior across all five execution paths.

## Behavioral Change

A learner can run a guarded calculation, enter it over several lines, inspect its definition and see an ownership error without losing prior results.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-WEB-007.
- [x] Add a starter, control-word highlighting, continuation feedback and guide text to `web/`. Keep comments and literals independent of block matching.
- [x] Add a checked example in `examples/` and shared cases in `tests/hosts.py` and `tests/browser.py`. Include branch-specific resource behavior.
- [x] Publish a trace of flag consumption and the two exits in `docs/learning/`. Pair a prediction exercise with an invalid ownership example and separate answers.

## Bug Fixes

None recorded.

## Risk + Rollback

Testing only positive divisors can miss a reversed or eagerly evaluated guard. Remove the starter and guide entry while retaining the compiler and regression fixtures.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Run the proposed body `dup 0= IF drop 0 ELSE 100 swap / THEN` on 0, 4 and −5. Require 0, 25 and −20 respectively on all five paths.
- [x] Deliberately reverse the arms and show that the tests fail. Compare bad-join diagnostics, continued input, reset and rollback in the terminal and offline touch playground.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- The example and browser starter failed their checks at `a22f1dd`. Added the playground in `7bd83f6` and [lessons 13–16](../../../../docs/learning/phase-6c.md) in `d73e7a9`. A temporary copy with the arms exchanged gave 0 for 4 and −5 and failed on zero. A second [mask experiment](../../../evidence/ADV-WEB-007.json) caught the same hazard.
- Both Rust workspace profiles passed 95 tests each. Formatting and strict Clippy passed. `python3 tests/hosts.py` passed 39 cases. `python3 tests/browser.py` covered program and diagnostic parity, recovery, 32/33 nesting, an offline touch layout at 390 px and the standalone document.
- Verified the four lessons, eight versioned practice tasks and counterexamples in the terminal. Inspected the guard starter on desktop and simulated phone layouts. No physical phone test was run.
- The changes are split into test, playground, learning and documentation commits for review.

## Check for Understanding

1. When the divisor is zero, what value remains immediately after `IF` and why does `drop 0` leave exactly one result?
2. Why do 4 and −5 fail to distinguish `share` from a version that masks the quotient, and which input reveals the mistake?
3. How does `check_conditionals` in `tests/browser.py` prove the failed definition was discarded without erasing earlier stack values?
4. Which component supplies the words that `web/editor.js` highlights, and how does the editor distinguish `"THEN"` from a delimiter?
5. How would you adapt the guard to skip an invalid pixel read without losing the image in either arm?
