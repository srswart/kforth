---
advance:
  id: "ADV-CORE-014"
  title: "Expose contract modes and seeded law runs"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "backend", "runtime"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T01:13:15Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 110
  risk_flags: ["public_api"]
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
      rationale: "The flag parser and probe transport had to evolve together to preserve seed precision on all runners."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-BACKEND-018](ADV-BACKEND-018.md), [ADV-BACKEND-019](ADV-BACKEND-019.md), [ADV-RUNTIME-012](ADV-RUNTIME-012.md).

Expose `--seed` for laws and `--contracts=trap|off` for builds without weakening test runs.

## Behavioral Change

Reproduce the same tuple on five runners using the printed seed. Default release emission to off, force checks in tests and reject malformed flags or contradictory selections.

## Implementation Tasks

- [x] Inspected `src/driver/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Share the generated cases across harnesses. Print attempts, discards, seed and both failing tuples. Document export defaults and the replay command.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

A valid maximum seed previously returned usage. Invalid, repeated or conflicting options now fail before launch.

## Risk + Rollback

An option can silently suppress guarantees. Remove the override and keep mandatory test instrumentation.

## Evidence

- [x] `cargo test --test cli` passed all 17 checks. The five-runner controls reproduced the same diagnostic text after rebuilding at the same path.
- [x] Verified [Lesson 118](../../../../docs/learning/phase-20b.md#118--when-is-a-green-run-misleading) and the [host controls](../../../../docs/evaluations/phase-20b.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-CORE-014.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 368 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20b.md) records the environment and limits. The combined phase scored 110 at `9742615` relative to `c869a31`. Review the focused commits below separately. The order keeps one language change traceable across the shared checker, interpreter and both emitters.

## Changes Made

Exposed decimal `--seed` for tests and `--contracts=off` or `--contracts=trap` for builds, including project and bundle selections. Shared tuple batches across independent guest frames and kept the build lock through replay. See `1de1aad` and `d8f8846`.

## Check for Understanding

1. Which checks run for `build` with no flags and for `test` with no flags?
2. Where does `src/driver/mod.rs` reject a repeated seed before reading the project?
3. How would a JavaScript number change the largest accepted seed?
4. Why does `src/driver/test.rs` send fewer tuples per launch for wide records?
5. Which observations distinguish a missing runner from a guest trap when replaying a failure?
