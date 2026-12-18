---
advance:
  id: "ADV-WEB-010"
  title: "Explain generated words and verify token dispatch on every host"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "repl", "hosts", "checker", "core"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T12:57:43.268747662Z
  review_time_estimate_minutes: 114
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 58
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

[Phase 8](../../../../docs/roadmap.md#phase-8) · [Current dictionary rules](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules) · Depends on [ADV-CORE-007](ADV-CORE-007.md)

Let learners trace a generated definition back to its source and predict which computation happens before execution.

## Behavioral Change

Dictionary inspection shows the origin and stack effect of a generated word. The same example uses compile-time computation, dictionary extension and runtime selection on all five paths.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-WEB-010.
- [x] Extend `words`, `see NAME` and the browser inspector to distinguish handwritten and generated definitions, show defining sites and describe token effects without exposing addresses.
- [x] Add an example under `examples/` with an adder specialized from `6 7 *` and a second adder specialized from 2. Use a runtime flag to select a typed token and apply it to 1.
- [x] Check both choices and a rejected redefinition in `tests/hosts.py` and `tests/browser.py`. Inspect the old definition after failure and verify the behavior of `clear`, `reset` and editor Run.
- [x] Add a trace and repair exercise under `docs/learning/`. Separate the staged value, generated word and selected target. Put the new practice prompt and checked answer in their respective files and record qualifying CFUNotes.

## Bug Fixes

None recorded.

## Risk + Rollback

A single successful result could hide a constant target or an inspector showing a discarded definition. Keep the earlier examples and remove the new inspector view and demonstration together until both choices and recovery are verified.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Verify 43 and 3 for opposite flags on native, WASI, compiled browser Wasm and both REPLs. Inspect each generated definition in both consoles.
- [x] Substitute a target with an incompatible effect and require a diagnostic before dispatch. Force a failing declaration and verify that the previous adder still works.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Red inspection test in 62f1430. Split the review across the [example](../../../../examples/dispatch.kf) and inspector in 17fb840, the [lessons](../../../../docs/learning/phase-8.md) in 87bc78c and contracts and [CFUNotes](../../../evidence/ADV-WEB-010.json) in 6ad8670. These changes share a single five-path acceptance example.
- All five paths agreed on 43 and 3. Rejected redefinition, incompatible effects and failed staging preserved earlier definitions. Ran four new lessons and eight practice answers with counterexamples against the terminal, then verified 435 documentation links.
- 142 tests passed in each Rust profile, plus strict Clippy and formatting, 81 host checks and 61 browser checks. Inspected the offline HTML in Chromium at widths 1280, 390 and 320. Physical devices and remote CI were outside these local checks.

## Check for Understanding

1. Which calculations in the dispatch example happen during checking, and which still depend on a flag?
2. How does `see add-42` locate both declarations? What happens if a prior comment contains a multibyte character or an earlier prompt was just an expression?
3. If both flags produce 43, how can you distinguish an incorrect capture from a quotation error with two direct calls?
4. After a rejected duplicate, what do you expect from `clear`, a failed editor Run and `reset`? Which operations discard existing tokens?
5. Why can a horizontal overflow test pass when a dictionary entry is hard to read? Which two phone widths would you compare?
