---
advance:
  id: "ADV-PACKAGES-004"
  title: "Share canonical lock handling without mixing trust"
  system: "081-freecast-core"
  primary_component: "packages"
  components: ["packages", "core"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T02:18:20Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
  risk_flags: ["migration"]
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
      rationale: "The bounded read and publication helpers already belonged to the package lock module."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-HOSTS-015](ADV-HOSTS-015.md), [ADV-PACKAGES-002](ADV-PACKAGES-002.md).

Reuse Phase 19 canonical encoding and bounded I/O for independent lock types.

## Behavioral Change

Round-trip the existing library lock byte for byte. Reject a solution header in its place and prove an interrupted publication leaves the dependency lock untouched.

## Implementation Tasks

- [x] Inspected `src/packages/lockfile.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Factor bounded UTF-8 line handling, SHA-256 helpers and atomic replacement from package-specific verification. Keep existing bundles readable.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

A failed pre-publication check leaves the previous file intact. A competing first writer cannot clobber an existing destination.

## Risk + Rollback

Shared parsing may let one file select another trust policy. Restore the original package reader and disable solution publication.

## Evidence

- [x] `cargo test --lib separate_headers` and `cargo test --test resolution` passed, including the earlier package round trip.
- [x] Verified [Lesson 124](../../../../docs/learning/phase-20c.md#124--which-lock-is-this) and the [host controls](../../../../docs/evaluations/phase-20c.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-PACKAGES-004.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`2d70de1` and `bf87597` share bounded decoding, digests and temporary-file publication. Each consumer still supplies its own header and schema.

## Check for Understanding

1. Which header should a solution reader require on the first line?
2. How does `lines` in `src/packages/lockfile.rs` reject the other format?
3. Why does the create path use a hard link while an update renames a staged file?
4. Which bytes should be visible if the validation callback fails after the staged file is synced?
5. How would you test durability across a machine restart separately from cancellation?
