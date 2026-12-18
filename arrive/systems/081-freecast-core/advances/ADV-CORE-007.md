---
advance:
  id: "ADV-CORE-007"
  title: "Evaluate bounded kforth expressions during compilation"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "syntax", "checker", "runtime", "repl", "backend"]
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
  status: planned
---

## Objective

[Phase 8](../../../../docs/roadmap.md#phase-8) · [Current dictionary rules](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules) · Depends on [ADV-CHECKER-011](ADV-CHECKER-011.md)

Allow a restricted kforth computation to supply a value for a definition before the program runs.

## Behavioral Change

An explicitly staged expression can compute the parameter of an adder. Checking produces an ordinary typed definition. Running it does not repeat the compile-time work or depend on the interactive stack.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CORE-007.
- [ ] Document the staging boundary and initial pure integer subset. Specify the required result shape, division errors and wrapping rules, and how expression results feed a defining word.
- [ ] Use checked operations and shared numeric semantics in an isolated evaluator. Validate transitive calls, including possible token targets. Reject host access, output, mutable session state and unapproved effects.
- [ ] Set deterministic limits on work, call depth and generated entries. Charge nested evaluation to the same budget. Report both the failing operation and its expansion site.
- [ ] Pass only the checked result to `src/backend` and `src/runtime`. Ensure `kforth check`, build and both REPLs agree on failures and discard tentative definitions.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Calling an apparently pure word could reach a side effect or restart a work budget through a nested call. Restrict the parameter to a checked literal until effect and budget validation cover all paths.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Compute `6 7 *` during checking and specialize an adder with the result. Inspect the checked definition and show that applying it to 1 yields 43 independently of session values.
- [ ] Fail on zero results, two results, division by zero, a hidden output operation and excessive expansion. Confirm that no generated name or output survives.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which part of the example runs once during checking and which part runs on every call?
2. Why must `6 7` be rejected even though the evaluator can read a valid integer at the top?
3. What would you inspect if a staged helper indirectly printed to the console?
4. How can many short expansions exhaust the compiler when each individual expansion fits under its limit?
