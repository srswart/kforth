---
advance:
  id: "ADV-CHECKER-012"
  title: "Bind named integers to checked template slots"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "runtime", "repl", "backend"]
  started_at: "2026-12-18T14:58:22.450992285+00:00"
  implementation_completed_at: 2026-12-18T15:02:17.097574432Z
  review_time_estimate_minutes: 56
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 28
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

[Phase 10](../../../../docs/roadmap.md#phase-10) · [Design proposal](../../../../docs/tech-direction/compile-time-programming.md) · Depends on [ADV-SYNTAX-006](ADV-SYNTAX-006.md)

Extend one placeholder to a fixed list of immutable captures while preserving existing defining words.

## Behavioral Change

An affine transform takes scale and offset from the staged stack in declaration order.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CHECKER-012.
- [x] Parse captures( and scoped param names. Check types, cardinality and use.
- [x] Evaluate the staged vector once. Specialize by slot, retain names in see and preserve integer shorthand.

## Bug Fixes

None recorded.

## Risk + Rollback

Reversing the stack silently swaps the coefficients. Keep legacy single-argument templates available.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Generate independent transforms and compare with handwritten arithmetic.
- [x] Reject unknown, missing, duplicated and borrowed captures.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- On work, d7af365 failed with expected parenthesis at captures(. Passing rerun included the existing library and dictionary tests. Native, WASI and Node Wasm agreed on −32 at 4. Verified independent case-folded slots and help. [Lesson 38](../../../../docs/learning/phase-10.md) and [observations](../../../evidence/ADV-CHECKER-012.json).

## Check for Understanding

1. Which capture gets 3 after `[ 3 2 swap ]` and how do the result IDs encode that order?
2. How does src/checker/dictionary.rs keep a second specialization from changing the first?
3. Why reject an owned String in an integer slot even when the template uses the slot once?
4. Which entry point tests the affine result on browser Wasm and how is it different from the command targets?
5. What input would hide an exchange of scale and offset?
