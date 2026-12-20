---
advance:
  id: "ADV-RUNTIME-012"
  title: "Generate, replay and shrink law cases"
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

Depends on [ADV-RUNTIME-011](ADV-RUNTIME-011.md).

Generate deterministic inputs for laws and reduce reproducible counterexamples.

## Behavioral Change

Replay the same 256 draws from a seed. Check signed boundaries and record fields. Flag 231 discards as vacuous, allow 230 and shrink a failure without breaking its assumption.

## Planned Implementation Tasks

- [ ] Inspect `src/runtime/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Version boundary ordering and seeded generation. Reset state per draw, count attempted and applicable cases and retain original and minimized tuples with the failure class.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A smaller tuple can exhibit a different fault. Disable shrinking and retain the original replayable failure.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. How many cases remain after 231 of 256 draws are discarded?
2. How should the runner traverse a two-field record without a Cartesian product?
3. Why discard a smaller input that now violates the assumption?
4. How would you distinguish a generator change from a nondeterministic law?
