---
advance:
  id: "ADV-PACKAGES-004"
  title: "Share canonical lock handling without mixing trust"
  system: "081-freecast-core"
  primary_component: "packages"
  components: ["packages", "core"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["migration"]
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

Depends on [ADV-HOSTS-015](ADV-HOSTS-015.md), [ADV-PACKAGES-002](ADV-PACKAGES-002.md).

Reuse Phase 19 canonical encoding and bounded I/O for independent lock types.

## Behavioral Change

Round-trip the existing library lock byte for byte. Reject a solution header in its place and prove an interrupted publication leaves the dependency lock untouched.

## Planned Implementation Tasks

- [ ] Inspect `src/packages/lockfile.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Factor bounded UTF-8 line handling, SHA-256 helpers and atomic replacement from package-specific verification. Keep existing bundles readable.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Shared parsing may let one file select another trust policy. Restore the original package reader and disable solution publication.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which bytes must remain identical after extracting the writer?
2. Where should type-specific header validation happen?
3. Why must two files with valid digests still fail if swapped?
4. How would a path on another machine affect a canonical entry?
