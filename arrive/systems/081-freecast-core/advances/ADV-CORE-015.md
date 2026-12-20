---
advance:
  id: "ADV-CORE-015"
  title: "Revalidate locked goals during offline project reads"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "synth", "packages"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["caching"]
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

Depends on [ADV-SYNTH-002](ADV-SYNTH-002.md), [ADV-PACKAGES-004](ADV-PACKAGES-004.md).

Load locked bodies as ordinary definitions and run the complete gate without starting search.

## Behavioral Change

Fail `check`, `build` and `test` on a missing, corrupt or stale solution with a named solve hint. Change a helper without changing its effect and catch the wrong result on reread.

## Planned Implementation Tasks

- [ ] Inspect `src/driver/project.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Verify both locks via the project inspection path. Handle standalone files and explicitly reject unsupported goal bundles. Keep verification read-only even for release builds with contracts off.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A fast path may trust stale code. Refuse goal-bearing input if verification cannot run and preserve dependency-only projects.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which goal state follows an edited example?
2. Where should project inspection distinguish the two lock failures?
3. Why can checking the saved body’s effect alone miss an edited helper?
4. How would you prove a read-only build never initializes an HTTP client?
