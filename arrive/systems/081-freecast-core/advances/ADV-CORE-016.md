---
advance:
  id: "ADV-CORE-016"
  title: "Solve selected goals offline and publish changes atomically"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "synth", "packages"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T02:18:20Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
  risk_flags: ["concurrency", "public_api"]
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
      rationale: "The solve command fits a dedicated driver module and uses the shared publisher."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-SYNTH-004](ADV-SYNTH-004.md), [ADV-CORE-015](ADV-CORE-015.md).

Expose `kforth solve file.kf [--goal name] [--offline]` as the sole writer of accepted source bodies.

## Behavioral Change

Solve one of two goals and preserve its sibling. Refuse no examples and no laws, warn below three examples without laws and leave the original file intact after failed search.

## Implementation Tasks

- [x] Inspected `src/driver/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Wire enumeration and replay to bounded search. Recheck the input revision before atomic publication, display changed bodies and record their provenance. Exercise interruption and concurrent edits.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

A later failed search, cancellation or changed input cannot replace the prior lock during the checked publication path.

## Risk + Rollback

A stale solve could overwrite a newer lock. Stop publication on a revision conflict and preserve the previous bytes.

## Evidence

- [x] `cargo test --test projects solve_only` and `cargo test --lib interrupted_or_racing` passed. The walkthrough selected a single goal and then replayed two bodies.
- [x] Verified [Lesson 130](../../../../docs/learning/phase-20c.md#130--publishing-one-answer) and the [host controls](../../../../docs/evaluations/phase-20c.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-CORE-016.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`9a1f61f` and `138273c` add explicit selection, local enumeration, replay, reports and guarded publication. `f443683` exercises a competing revision.

## Check for Understanding

1. Which entry remains open after solving just `twice` in lesson 130?
2. Which inputs are captured again in `src/driver/solve.rs` before publishing?
3. Why does a single example produce a warning while a signature alone blocks search?
4. How would you prove a failed second solve preserved an earlier accepted body byte for byte?
5. What would you need to test on Windows before relying on replacement of a locked destination?
