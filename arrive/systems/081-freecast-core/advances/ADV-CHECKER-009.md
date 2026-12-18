---
advance:
  id: "ADV-CHECKER-009"
  title: "Move typed values through a checked return stack"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "runtime", "backend", "repl", "core", "hosts"]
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

[Phase 6D](../../../../docs/roadmap.md#phase-6d) · [Loop design](../../../../docs/tech-direction/phase-6.md#6d--structured-loops-and-checked-return-stack-operations) · Depends on [ADV-WEB-007](ADV-WEB-007.md)

Give a word temporary storage with proposed `>R`, `R>` and `R@` operations. Keep control information inaccessible to the program.

## Behavioral Change

A transfer preserves the identity of an owner. A peek obeys the same copy restrictions as `dup`. A call cannot consume a caller’s saved values.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CHECKER-009.
- [ ] Specify the lifetime of a return-stack frame, its limits, how `depth` counts data values and how an interactive submission ends. Require balance at word and submission boundaries.
- [ ] Extend `src/checker` to track both stacks through conditional joins. Define and test the safe cases for moving a borrowed owner or a reference.
- [ ] Use checked slots in `src/runtime` and Rust locals in `src/backend`. Document the stack effects and the distinction from a traditional return address.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Exposing the actual call stack would let a saved value interfere with control flow. Remove the transfer words and restore the previous single-stack checks together.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Check `9 >R 4 R> -` gives −5 and `9 >R R@ R> +` gives 18. Verify `sample >R R> & width nip` returns 256 without a clone.
- [ ] Reject an empty pop, a callee taking a caller slot, a missing restore, an owner peek and unequal branch exits. Verify failure leaves the interactive session intact.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which stack contributes to `depth` between `9 >R` and `R>`?
2. What must `src/checker/loans.rs` remember when an owner changes stack position?
3. Why can `R@` read a saved integer but not duplicate a saved image?
4. How would you diagnose one conditional arm returning with an extra saved value?
