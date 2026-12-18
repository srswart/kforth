---
advance:
  id: "ADV-CHECKER-009"
  title: "Move typed values through a checked return stack"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "runtime", "backend", "repl", "core", "hosts"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T09:50:43.827339117Z
  review_time_estimate_minutes: 51
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 25
  risk_flags: [public_api]
  evidence: [tidy:preparatory, tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: applied
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 6D](../../../../docs/roadmap.md#phase-6d) · [Loop design](../../../../docs/tech-direction/phase-6.md#6d--structured-loops-and-checked-return-stack-operations) · Depends on [ADV-WEB-007](ADV-WEB-007.md)

Give a word temporary storage with proposed `>R`, `R>` and `R@` operations. Keep control information inaccessible to the program.

## Behavioral Change

A transfer preserves the identity of an owner. A peek obeys the same copy restrictions as `dup`. A call cannot consume a caller’s saved values.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CHECKER-009.
- [x] Specify the lifetime of a return-stack frame, its limits, how `depth` counts data values and how an interactive submission ends. Require balance at word and submission boundaries.
- [x] Extend `src/checker` to track both stacks through conditional joins. Define and test the safe cases for moving a borrowed owner or a reference.
- [x] Use checked slots in `src/runtime` and Rust locals in `src/backend`. Document the stack effects and the distinction from a traditional return address.

## Bug Fixes

None recorded.

## Risk + Rollback

Exposing the actual call stack would let a saved value interfere with control flow. Remove the transfer words and restore the previous single-stack checks together.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Check `9 >R 4 R> -` gives −5 and `9 >R R@ R> +` gives 18. Verify `sample >R R> & width nip` returns 256 without a clone.
- [x] Reject an empty pop, a callee taking a caller slot, a missing restore, an owner peek and unequal branch exits. Verify failure leaves the interactive session intact.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Grouped the checker state in `bdf3865` and reran the previous suite. Five cases failed at `960b44c`. The workspace suite passed after adding frame-local transfers, checked peeks and two-stack joins.
- Checked all three examples in the [return stack contract](../../../../docs/tech-direction/prototype-contract.md#phase-6d-return-stack) and tests. A compiled program combining a borrowed image read with two nines printed 274. The runtime test checks allocation identity.
- The [compatibility experiment](../../../evidence/ADV-CHECKER-009.json) documents the three previously definable names.

## Check for Understanding

1. Predict both stacks immediately after `9 >R R@ depth`. What does `R>` change?
2. Why does `sample & >R drop` fail, while `sample & swap >R width R> drop` succeeds?
3. How do the operand and result IDs for `R@` differ from those for `R>` in the checker test?
4. Which check prevents `1 IF 5 >R THEN` from hiding a saved value behind matching data stack heights?
5. Why would a suite of valid v0.4.2 programs miss a name collision, and what happens to a user word named `r@`?
