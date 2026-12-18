---
advance:
  id: "ADV-SYNTAX-004"
  title: "Parse structured loops and check both stacks on every path"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "checker", "repl", "core", "hosts"]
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

[Phase 6D](../../../../docs/roadmap.md#phase-6d) · [Loop design](../../../../docs/tech-direction/phase-6.md#6d--structured-loops-and-checked-return-stack-operations) · Depends on [ADV-CHECKER-009](ADV-CHECKER-009.md)

Propose `BEGIN … WHILE … REPEAT` and `BEGIN … UNTIL` as the first structured forms. Define which values flow from the loop header to a repeat or exit.

## Behavioral Change

The checker validates a whole iteration without running it. A loop may change values while preserving the required types and ownership relationships at the next iteration.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-SYNTAX-004.
- [ ] Parse nested delimiters and preserve opening and closing spans in `src/syntax`. Distinguish incomplete input from misplaced markers in `src/repl`.
- [ ] In `src/checker` consume an integer flag at the test, check every repeat against the header, and derive the exit state for both data and return stacks. Account for the zero-trip path of a pre-test loop.
- [ ] Describe how loop-carried values receive fresh IDs while retained owners and loans stay related. Report unsupported execution until the consumers are ready.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A one-pass comparison of heights could miss a loan that survives into a later iteration. Keep loop syntax unavailable if the checker cannot prove the state at each repeat and exit.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Check `3 BEGIN dup 0> WHILE 1- REPEAT` and `1 BEGIN 1- dup 0= UNTIL`. Verify the test consumes only the flag.
- [ ] Reject a body that adds a value, loses an owner, leaks a loan or leaves an extra return-stack item. Check unmatched closers and continuation through a nested conditional.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. How many times should the countdown body run when supplied zero?
2. What stack reaches `UNTIL` after the first decrement of 1?
3. Which two states must `src/checker` compare if the body saves an image with `>R`?
4. How could a body preserve all data types and still invalidate the next exclusive borrow?
