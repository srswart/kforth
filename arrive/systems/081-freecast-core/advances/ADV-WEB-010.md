---
advance:
  id: "ADV-WEB-010"
  title: "Explain generated words and verify token dispatch on every host"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "repl", "hosts", "checker", "core"]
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

[Phase 8](../../../../docs/roadmap.md#phase-8) · [Current dictionary rules](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules) · Depends on [ADV-CORE-007](ADV-CORE-007.md)

Let learners trace a generated definition back to its source and predict which computation happens before execution.

## Behavioral Change

Dictionary inspection shows the origin and stack effect of a generated word. The same example uses compile-time computation, dictionary extension and runtime selection on all five paths.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-WEB-010.
- [ ] Extend `words`, `see NAME` and the browser inspector to distinguish handwritten and generated definitions, show defining sites and describe token effects without exposing addresses.
- [ ] Add an example under `examples/` with an adder specialized from `6 7 *` and a second adder specialized from 2. Use a runtime flag to select a typed token and apply it to 1.
- [ ] Check both choices and a rejected redefinition in `tests/hosts.py` and `tests/browser.py`. Inspect the old definition after failure and verify the behavior of `clear`, `reset` and editor Run.
- [ ] Add a trace and repair exercise under `docs/learning/`. Separate the staged value, generated word and selected target. Put the new practice prompt and checked answer in their respective files and record qualifying CFUNotes.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A single successful result could hide a constant target or an inspector showing a discarded definition. Keep the earlier examples and remove the new inspector view and demonstration together until both choices and recovery are verified.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Verify 43 and 3 for opposite flags on native, WASI, compiled browser Wasm and both REPLs. Inspect each generated definition in both consoles.
- [ ] Substitute a target with an incompatible effect and require a diagnostic before dispatch. Force a failing declaration and verify that the previous adder still works.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. For the two adders, what values are fixed during checking and which input can still change the result at runtime?
2. Which information from `src/checker` would let `see` locate both the generated name and its template?
3. If the example always returns 43, what would you test to distinguish bad dispatch from bad parameter capture?
4. What should still resolve after `clear`, and how would you verify that a failed redefinition left it unchanged?
