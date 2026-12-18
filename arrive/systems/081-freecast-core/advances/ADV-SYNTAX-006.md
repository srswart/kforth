---
advance:
  id: "ADV-SYNTAX-006"
  title: "Compute named constants with the isolated evaluator"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "checker", "repl", "core"]
  started_at: "2026-12-18T14:58:22.450992285+00:00"
  implementation_completed_at: 2026-12-18T15:00:16.428607660Z
  review_time_estimate_minutes: 41
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 19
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

[Phase 10](../../../../docs/roadmap.md#phase-10) · [Design proposal](../../../../docs/tech-direction/compile-time-programming.md) · Depends on [ADV-HOSTS-004](ADV-HOSTS-004.md)

Let a staged expression supply the value of a constant without exposing the runtime stack.

## Behavioral Change

An earlier constant can participate in another constant and in a template argument.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-SYNTAX-006.
- [x] Extend bracket syntax in src/syntax. Preserve the existing literal and make forms.
- [x] Reuse purity, diagnostics, cache and rollback from src/checker/stage.rs.

## Bug Fixes

None recorded.

## Risk + Rollback

An invalid candidate could consume the next prompt’s budget. Remove the computed declaration branch if rollback fails.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Compare a computed answer with 42 and inspect the emitted literal.
- [x] Reject a forward reference, a second result, a hidden effect and exhausted shared fuel.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- On work, 55a1f56 failed at constant because the grammar required make. Passing rerun covered the library, dictionary and staged constant tests. The compiled fixture returned 43 in native, Wasmtime and Node Wasm. Reviewed [lesson 37](../../../../docs/learning/phase-10.md) and [decision notes](../../../evidence/ADV-SYNTAX-006.json).

## Check for Understanding

1. Predict the stack after `99` followed by `[ depth ] constant d d`.
2. Why does src/checker/mod.rs resolve the expression after parsing the name?
3. Where should a staged division by zero and its proposed constant be reported?
4. Why does a fault after a successful calculation test more than a division inside the brackets?
5. Can an earlier constant feed a template at the end of a long session without a second instruction allowance?
