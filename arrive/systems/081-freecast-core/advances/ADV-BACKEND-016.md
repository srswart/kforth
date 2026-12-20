---
advance:
  id: "ADV-BACKEND-016"
  title: "Emit isolated test entry points through Rust"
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

Depends on [ADV-RUNTIME-010](ADV-RUNTIME-010.md).

Produce test-only entry points for native, WASI and Rust-generated browser Wasm from the same checked cases.

## Behavioral Change

Run a division trap followed by a successful square. Report both results even when the first aborts its process. Compare a release export list with its pre-test baseline.

## Planned Implementation Tasks

- [ ] Inspect `src/backend/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Generate separate invocations for the two sides. Preserve ordered integer groups and classified failures across process or module boundaries.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A fatal trap can lose the entire suite. Turn off Rust harness emission and report the unavailable path explicitly.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. What result does a second invocation of `7 square` need after a trap?
2. How can the emitter keep a test reachable without exporting it in release mode?
3. Why is a failed Cargo build insufficient evidence of a runtime trap?
4. How would an empty expected stack travel across the harness boundary?
