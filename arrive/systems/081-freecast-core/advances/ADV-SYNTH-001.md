---
advance:
  id: "ADV-SYNTH-001"
  title: "Identify specifications and encode solution locks"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth", "checker", "packages"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T02:18:20Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
  risk_flags: ["caching", "public_api"]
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
      rationale: "New schema code uses the shared line reader and digest helpers directly."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-CHECKER-020](ADV-CHECKER-020.md), [ADV-PACKAGES-004](ADV-PACKAGES-004.md).

Bind each goal to its exact specification, permitted vocabulary and recorded candidate in `kforth.solve.lock`.

## Behavioral Change

Reordering unrelated declarations must preserve identity. Changing a law or limit reopens the goal. An effect change schedules revalidation. Reject a mismatched body hash or duplicate entry.

## Implementation Tasks

- [x] Inspected `src/synth` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Version and sort qualified entries. Include canonical restriction, clause, example and law bytes, seeds, provenance and passed counts. Round-trip body text containing delimiters with bounded decoding.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Duplicate rows, changed bodies with stale digests and unsupported policy fields fail decoding.

## Risk + Rollback

Ambiguous field boundaries allow accidental identity reuse. Reject unrecognized formats and require explicit regeneration.

## Evidence

- [x] `cargo test --lib lock_identity` passed. Both clean searches agreed after dropping the clock field.
- [x] Verified [Lesson 125](../../../../docs/learning/phase-20c.md#125--what-makes-two-goals-the-same) and the [host controls](../../../../docs/evaluations/phase-20c.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-SYNTH-001.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`8f77420` and `f5b6791` encode ordered, qualified entries with separate fingerprints, policy, counts, seeds and proposer provenance.

## Check for Understanding

1. Which fields identify what the goal requests and which describe a particular search?
2. In `src/synth/lock.rs`, how does `identity` include the text of a linked law?
3. Why should appending a separate test leave the specification digest alone?
4. What would happen if a user edited the body and kept its old digest?
5. How could you change the policy for splitting examples without accidentally reusing previous counts?
