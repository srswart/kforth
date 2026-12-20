---
advance:
  id: "ADV-RUNTIME-011"
  title: "Enforce entry and exit contracts in the interpreter"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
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

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-CHECKER-019](ADV-CHECKER-019.md).

Run checked preconditions before a body and guarantees before publishing its result.

## Behavioral Change

Reject reversed bounds before any write. Force a false guarantee after writing and verify the original store, output and caller stack with both call and clause locations.

## Planned Implementation Tasks

- [ ] Inspect `src/runtime/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Snapshot only entry integers, borrow owners temporarily and implement `ContractCheck` under the active execution budget for nested and indirect calls.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Checking only at public entry skips inner calls. Disable contracted definitions until every call path is instrumented.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which integer survives an input-consuming body for a guarantee?
2. Where must a precondition run relative to the first write?
3. Why would cloning an input owner change the result of this experiment?
4. How would a failed guarantee inside an indirect call affect the outer transaction?
