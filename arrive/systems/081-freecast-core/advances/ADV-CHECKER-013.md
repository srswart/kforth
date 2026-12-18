---
advance:
  id: "ADV-CHECKER-013"
  title: "Emit bounded instruction sequences from compiler words"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "backend", "repl", "runtime"]
  started_at: "2026-12-18T14:58:22.450992285+00:00"
  implementation_completed_at: 2026-12-18T15:08:18.990845145Z
  review_time_estimate_minutes: 70
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 37
  risk_flags: [public_api]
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

[Phase 10](../../../../docs/roadmap.md#phase-10) · [Design proposal](../../../../docs/tech-direction/compile-time-programming.md) · Depends on [ADV-CORE-009](ADV-CORE-009.md)

Provide a restricted way to insert checked instructions without adding runtime frames.

## Behavioral Change

An earlier compiler word expands in a definition. It cannot be called as an ordinary word.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CHECKER-013.
- [x] Add compiler: with explicit literal and postpone operations. Resolve references at definition time.
- [x] Validate each use, enforce code size and expansion depth and reject compiler access from staging and direct execution.

## Bug Fixes

None recorded.

## Risk + Rollback

An unbounded recipe could exhaust memory while checking. Remove the compiler declaration if expansion exceeds the dictionary limits.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Inspect generated operations and compare the result with a handwritten sequence.
- [x] Verify rejection of malformed recipes, recursive expansion and borrowed moves.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- On work, d96e783 failed at compiler:. Twelve metaprogramming tests, the library, dictionary and workspace Clippy passed after implementation. Native and WASI returned 42. Browser Wasm in Node gave 42 and 10 for 6 and −2. Tested nested expansion caps, output omission and loan checks. [Lesson 40](../../../../docs/learning/phase-10.md) and [notes](../../../evidence/ADV-CHECKER-013.json).

## Check for Understanding

1. Why can `literal` still name an ordinary Phase 8 template outside a compiler recipe?
2. Where is the target of `postpone ' inc` resolved in src/checker/mod.rs?
3. Why must replay allocate fresh IDs instead of copying a checked instruction vector into the caller?
4. Which checks catch direct recursion, a long linear chain and exponential growth respectively?
5. Why does compiling a recipe containing `emit` add no output interface until the recipe is used?
