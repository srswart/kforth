---
advance:
  id: "ADV-BACKEND-017"
  title: "Emit direct Wasm assertion probes"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime"]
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

[Phase 20A](../../../../docs/roadmap.md#phase-20a) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-a)

Depends on [ADV-RUNTIME-010](ADV-RUNTIME-010.md), [ADV-HOSTS-012](ADV-HOSTS-012.md).

Emit bounded direct Wasm probes with independent state and no Cargo dependency.

## Behavioral Change

Observe `[1, 2]` distinctly from `[2, 1]`. Trap after a buffer write, then verify an unchanged read in a fresh case and a clean production module.

## Planned Implementation Tasks

- [ ] Inspect `src/backend/direct.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Map harness indices separately from linked word IDs. Supply a bounded result channel and distinguish a guest trap from a module validation error.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

An extra helper can shift a token target. Remove harness entry points and reject direct test requests until index checks pass.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which order must a two-value probe preserve?
2. How do direct function indices differ from dictionary positions?
3. Why cannot a failed module validation satisfy `ExpectTrap`?
4. Which extra probe would expose a stale buffer after successful execution?
