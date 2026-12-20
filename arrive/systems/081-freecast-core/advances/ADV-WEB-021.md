---
advance:
  id: "ADV-WEB-021"
  title: "Enumerate goals locally in a cancellable browser worker"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "synth", "repl"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["concurrency"]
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

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-REPL-006](ADV-REPL-006.md), [ADV-WEB-020](ADV-WEB-020.md).

Let an offline browser enumerate a goal locally without any HTTP proposer or key handling.

## Behavioral Change

With network blocked, solve the restricted goal, view its provenance and run the result. Cancel a second search, edit the source and discard any late answer.

## Planned Implementation Tasks

- [ ] Inspect `src/web/compiler.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Pass bounded in-memory requests to a disposable worker. Preserve prior session and downloaded modules on failure. Test touch controls and explicit lock import or export.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

An old worker might install a stale body. Disable browser search and keep local test execution.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which body should the browser and terminal choose for the same restricted goal?
2. Where should worker revision checks run before publication?
3. Why is hiding the model button insufficient to guarantee offline behavior?
4. How would you demonstrate that a download still works after cancellation?
