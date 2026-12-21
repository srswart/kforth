---
advance:
  id: "ADV-CORE-015"
  title: "Revalidate locked goals during offline project reads"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "synth", "packages", "checker"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T02:18:20Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
  risk_flags: ["caching"]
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
      rationale: "The existing driver has shared project and standalone entry points."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-SYNTH-002](ADV-SYNTH-002.md), [ADV-PACKAGES-004](ADV-PACKAGES-004.md).

Load locked bodies as ordinary definitions and run the complete gate without starting search.

## Behavioral Change

Fail `check`, `build` and `test` on a missing, corrupt or stale solution with a named solve hint. Change a helper without changing its effect and catch the wrong result on reread.

## Implementation Tasks

- [x] Inspected `src/driver/project.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Verify both locks via the project inspection path. Handle standalone files and explicitly reject unsupported goal bundles. Keep verification read-only even for release builds with contracts off.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

A changed helper can reopen a goal even if the signature, vocabulary digest and saved body all remain the same.

## Risk + Rollback

A fast path may trust stale code. Refuse goal-bearing input if verification cannot run and preserve dependency-only projects.

## Evidence

- [x] `cargo test --lib verify_locks_even` and `cargo test --test projects` passed. Missing locks blocked check, build and test without creating a file.
- [x] Verified [Lesson 129](../../../../docs/learning/phase-20c.md#129--when-a-helper-changes) and the [host controls](../../../../docs/evaluations/phase-20c.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-CORE-015.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`16876be` and `c75fca5` verify saved bodies on executable reads, preserve package inspection and reject unsupported goal bundles.

## Check for Understanding

1. Where is the lock located for a single source and for a project?
2. Follow `Solutions::verify` in `src/synth/mod.rs`. When are assertions installed in the checked module?
3. How can replacing `dup +` with `1+` invalidate a previously accepted body without changing a single effect?
4. Why does a release build with contracts off still verify the saved goal?
5. What additional evidence would a portable goal bundle need to carry?
