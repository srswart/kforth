---
advance:
  id: "ADV-RUNTIME-011"
  title: "Enforce entry and exit contracts in the interpreter"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "repl", "core"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T01:13:15Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 110
  risk_flags: []
  evidence: ["tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "The execution frame already staged storage and output. Contract failure carries new source information through that same boundary."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-CHECKER-019](ADV-CHECKER-019.md).

Run checked preconditions before a body and guarantees before publishing its result.

## Behavioral Change

Reject reversed bounds before any write. Force a false guarantee after writing and verify the original store, output and caller stack with both call and clause locations.

## Implementation Tasks

- [x] Inspected `src/runtime/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Snapshot only entry integers, borrow owners temporarily and implement `ContractCheck` under the active execution budget for nested and indirect calls.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

An invalid input originally returned 1 above a retained 42. It now fails before writes, and a failed guarantee discards tentative effects.

## Risk + Rollback

Checking only at public entry skips inner calls. Disable contracted definitions until every call path is instrumented.

## Evidence

- [x] `cargo test --lib contract_checks` passed direct, nested and indirect failures, ownership, loop snapshots, budget exhaustion and recovery.
- [x] Verified [Lesson 114](../../../../docs/learning/phase-20b.md#114--what-happens-to-a-failed-write) and the [host controls](../../../../docs/evaluations/phase-20b.md).

## CI Evidence Notes

Local checks included strict Clippy, 368 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20b.md) records the environment and limits. The combined phase scored 110 at `9742615` relative to `c869a31`. Review the focused commits below separately. The order keeps one language change traceable across the shared checker, interpreter and both emitters.

## Changes Made

Ran entry and exit checks under the interpreter budget. Saved entry integers as needed, preserved owned moves and attached the nearest call site to false flags. See `46683e9` and `6e66a5b`.

## Check for Understanding

1. Which values remain after a failed guarantee with prefix 42 and initial cell 7?
2. Where does `src/runtime/mod.rs` attach a caller to a failing nested check?
3. How does a failed precondition differ from a failed guarantee when observing tentative output in a debugger?
4. Why would cloning a consumed input String to test its old length change the ownership rules?
5. What should happen when a predicate uses the last instruction allowed to its caller?
