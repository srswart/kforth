---
advance:
  id: "ADV-CORE-009"
  title: "Splice typed quotations through private helpers"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "checker", "syntax", "runtime", "backend", "repl"]
  started_at: "2026-12-18T14:58:22.450992285+00:00"
  implementation_completed_at: 2026-12-18T15:05:51.017331081Z
  review_time_estimate_minutes: 80
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 44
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

[Phase 10](../../../../docs/roadmap.md#phase-10) · [Design proposal](../../../../docs/tech-direction/compile-time-programming.md) · Depends on [ADV-CHECKER-012](ADV-CHECKER-012.md)

Compose runtime behavior while keeping captures and host dictionaries separate.

## Behavioral Change

A template can apply an input fragment twice, with a checked effect at both sites.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CORE-009.
- [x] Check code( effects and brace-delimited fragments, with isolated stacks and source spans.
- [x] Bind splices to private calls. Preserve forward-reference checks, dictionary identities, output ABI, budgets and rollback.

## Bug Fixes

None recorded.

## Risk + Rollback

Hidden helpers could shift retained token IDs. Disable code captures if dictionary growth changes a target.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Apply an increment twice, test a moved owner, and exercise a hidden runtime binding.
- [x] Reject mismatched effects, unbalanced return stacks, escaping loans and impure staged calls.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- On work, 9c2b6e7 rejected code( as an integer capture. After  the implementation, nine metaprogramming tests passed along with the dictionary and library checks and workspace Clippy. Checked [lesson 39](../../../../docs/learning/phase-10.md) and [the identity decision](../../../evidence/ADV-CORE-009.json).
- Native, Wasmtime and Node Wasm returned 42 from two splices. A second private helper containing a Rust binding returned 891568578 on all three. The module preserved the no-output ABI. The generated-entry limit rejected 85 more two-helper expansions after one success.

## Check for Understanding

1. Which of the two stages executes the braces in `[ { 1+ } ] make twice plus-two`?
2. How does src/checker/quotation.rs check the return effect and identify the failing fragment?
3. Why is repeating a String transformation safe while duplicating its input can be illegal?
4. What would happen to a retained execution token if a helper occupied a public index?
5. How does an indirect call to an output-producing fragment fail in later staging?
