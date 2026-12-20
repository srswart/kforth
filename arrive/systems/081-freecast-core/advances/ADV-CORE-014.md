---
advance:
  id: "ADV-CORE-014"
  title: "Expose contract modes and seeded law runs"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "backend", "runtime"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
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

Depends on [ADV-BACKEND-018](ADV-BACKEND-018.md), [ADV-BACKEND-019](ADV-BACKEND-019.md), [ADV-RUNTIME-012](ADV-RUNTIME-012.md).

Expose `--seed` for laws and `--contracts=trap|off` for builds without weakening test runs.

## Behavioral Change

Reproduce the same tuple on five runners using the printed seed. Default release emission to off, force checks in tests and reject malformed flags or contradictory selections.

## Planned Implementation Tasks

- [ ] Inspect `src/driver/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Share the generated cases across harnesses. Print attempts, discards, seed and both failing tuples. Document export defaults and the replay command.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

An option can silently suppress guarantees. Remove the override and keep mandatory test instrumentation.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which mode applies to an ordinary release build?
2. Where does the driver attach a seed to a run on WASI?
3. How could passing an off flag into a test hide a failure?
4. What must a replay command preserve when the target changes?
