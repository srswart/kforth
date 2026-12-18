---
advance:
  id: "ADV-CORE-007"
  title: "Evaluate bounded kforth expressions during compilation"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "syntax", "checker", "runtime", "repl", "backend"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T12:50:50.276223098Z
  review_time_estimate_minutes: 72
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 38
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

[Phase 8](../../../../docs/roadmap.md#phase-8) · [Current dictionary rules](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules) · Depends on [ADV-CHECKER-011](ADV-CHECKER-011.md)

Allow a restricted kforth computation to supply a value for a definition before the program runs.

## Behavioral Change

An explicitly staged expression can compute the parameter of an adder. Checking produces an ordinary typed definition. Running it does not repeat the compile-time work or depend on the interactive stack.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CORE-007.
- [x] Document the staging boundary and initial pure integer subset. Specify the required result shape, division errors and wrapping rules, and how expression results feed a defining word.
- [x] Use checked operations and shared numeric semantics in an isolated evaluator. Validate transitive calls, including possible token targets. Reject host access, output, mutable session state and unapproved effects.
- [x] Set deterministic limits on work, call depth and generated entries. Charge nested evaluation to the same budget. Report both the failing operation and its expansion site.
- [x] Pass only the checked result to `src/backend` and `src/runtime`. Ensure `kforth check`, build and both REPLs agree on failures and discard tentative definitions.

## Bug Fixes

None recorded.

## Risk + Rollback

Calling an apparently pure word could reach a side effect or restart a work budget through a nested call. Restrict the parameter to a checked literal until effect and budget validation cover all paths.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Compute `6 7 *` during checking and specialize an adder with the result. Inspect the checked definition and show that applying it to 1 yields 43 independently of session values.
- [x] Fail on zero results, two results, division by zero, a hidden output operation and excessive expansion. Confirm that no generated name or output survives.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Red tests at 057a3a1 and 602c1df preceded [isolated staging](../../../../docs/tech-direction/prototype-contract.md#phase-8-compile-time-expressions) and diagnostic ordering. The checked adder contains 42 and addition. Cache entries are committed with the source prefix and discarded on failed execution.
- Native and WASI returned 43. Node Wasm gave 43 and 0 for inputs 1 and −42. The 140-test workspace suite and strict Clippy passed before the extra diagnostic regression. All nine dictionary tests passed after it. See the [CFUNotes](../../../evidence/ADV-CORE-007.json).

## Check for Understanding

1. Where can you see the captured 42 after checking, and what happens if the interactive stack already contains 100?
2. Why are both `[ 6 7 ]` and `[ ' quiet ]` invalid even though they leave a top value?
3. What should happen if a token in an untaken arm names a printing helper? Why validate effects before counting results?
4. How can one error refer to a previously committed helper and a new generated word? How should the renderer locate both sites?
5. Why should two successful expansions share one instruction budget? What happens to tentative charges after a failed edit?
