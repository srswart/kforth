---
advance:
  id: "ADV-SYNTAX-004"
  title: "Parse structured loops and check both stacks on every path"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "checker", "repl", "core", "hosts"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T09:53:34.199154993Z
  review_time_estimate_minutes: 58
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 29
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

[Phase 6D](../../../../docs/roadmap.md#phase-6d) · [Loop design](../../../../docs/tech-direction/phase-6.md#6d--structured-loops-and-checked-return-stack-operations) · Depends on [ADV-CHECKER-009](ADV-CHECKER-009.md)

Propose `BEGIN … WHILE … REPEAT` and `BEGIN … UNTIL` as the first structured forms. Define which values flow from the loop header to a repeat or exit.

## Behavioral Change

The checker validates a whole iteration without running it. A loop may change values while preserving the required types and ownership relationships at the next iteration.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-SYNTAX-004.
- [x] Parse nested delimiters and preserve opening and closing spans in `src/syntax`. Distinguish incomplete input from misplaced markers in `src/repl`.
- [x] In `src/checker` consume an integer flag at the test, check every repeat against the header, and derive the exit state for both data and return stacks. Account for the zero-trip path of a pre-test loop.
- [x] Describe how loop-carried values receive fresh IDs while retained owners and loans stay related. Report unsupported execution until the consumers are ready.

## Bug Fixes

None recorded.

## Risk + Rollback

A one-pass comparison of heights could miss a loan that survives into a later iteration. Keep loop syntax unavailable if the checker cannot prove the state at each repeat and exit.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Check `3 BEGIN dup 0> WHILE 1- REPEAT` and `1 BEGIN 1- dup 0= UNTIL`. Verify the test consumes only the flag.
- [x] Reject a body that adds a value, loses an owner, leaks a loan or leaves an extra return-stack item. Check unmatched closers and continuation through a nested conditional.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Four syntax, checker and terminal tests failed at `aaa31fb`. The workspace tests and strict Clippy passed after implementing paired markers and checked loop states.
- Both forms share the [32-level control limit](../../../../docs/tech-direction/prototype-contract.md#phase-6d-loops). The terminal recovers from misplaced closers. `kforth check` accepted a countdown, and execution remained explicitly unavailable until ADV-RUNTIME-005.
- The [loan experiment](../../../evidence/ADV-SYNTAX-004.json) compares a test that leaves a loan with one that returns a scalar. The checker also rejects a false loop whose body would lose an input on repetition.

## Check for Understanding

1. Why does the first `0` in `0 BEGIN dup 0> WHILE 1- REPEAT` survive while the result of `0>` disappears?
2. What happens to each stack at the false exit of `BEGIN 9 >R 5 0 WHILE drop R> drop REPEAT R>`?
3. Why does `Loans::check_exit` matter even when the body releases the reference before every repeat?
4. Where does `Body::loop_block` distinguish a changing input from an unchanged prefix when a loop sits inside an IF?
5. How does the parser distinguish an incomplete `BEGIN 1 WHILE` from an invalid `BEGIN 1 WHILE UNTIL`?
