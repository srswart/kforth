---
advance:
  id: "ADV-RUNTIME-010"
  title: "Run assertions without committing state"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "repl", "core"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-20T18:47:37Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 99
  risk_flags: ["concurrency"]
  evidence: ["tdd:red-green", "tidy:preparatory", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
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

[Phase 20A](../../../../docs/roadmap.md#phase-20a) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-a)

Depends on [ADV-CHECKER-017](ADV-CHECKER-017.md).

Observe assertions in discard-only transactions with the existing work budgets.

## Behavioral Change

Write a cell, mutate a buffer and print in a passing case. A second case, a failing case and the next prompt must see the original state and no leaked output.

## Implementation Tasks

- [x] Inspected `src/runtime/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Give each side the same baseline. Join workers, release loans and restore session state on success, failure, trap or cancellation. Distinguish budget errors from infrastructure faults.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

An editor file containing a failing test made a later passing prompt report one failure as well. Restrict execution to spans from the new submission. Browser tasks use local dispatch for test snapshots.

## Risk + Rollback

Committing a successful probe makes order matter. Disable assertion execution and retain ordinary submission behavior.

## Evidence

- [x] `assertion_transactions_always_discard_effects` and `prompt_test_does_not_run_cases_loaded_from_an_editor_file` verify both transaction outcomes, output, buffer contents, expected-side traps, budget exhaustion and reuse.
- [x] Verified [Lesson 106](../../../../docs/learning/phase-20a.md#106--should-a-passing-write-survive) and the [host controls](../../../../docs/evaluations/phase-20a.md).

## CI Evidence Notes

Local verification included formatting, strict Clippy, 354 Rust tests, the host and browser suites and focused five-runner controls. See the [commands, results and scope](../../../../docs/evaluations/phase-20a.md). The reviewability score of 99 covers the combined phase at `3a3c48f` relative to `6c44700`. Review the commits listed below separately.

## Changes Made

`9dff75d` extracted shared frame execution with 86 existing tests green. `2439d32` then returned a bare `ok` for four cases. `1c3a8b1` added `src/runtime/assertions.rs` and wired it into `src/repl/mod.rs`. `a0c1b0b` and `2d2a3d0` isolate new prompt cases.

## Check for Understanding

1. Which integers appear on the two sides of the first write in Lesson 106?
2. Where in `test_snapshot` does the right side acquire its initial store and view?
3. Why does an error in the expected expression fail even when the actual side traps too?
4. Which byte boundary prevents a saved editor test from running at the next prompt?
5. How does a dropped task handle finish its work before the snapshot is discarded?
