---
advance:
  id: "ADV-CORE-018"
  title: "Serve bounded JSON requests to a host coordinator"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "synth"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["caching", "public_api"]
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

[Phase 20E](../../../../docs/roadmap.md#phase-20e) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-e) · [Decision rule](../../../../docs/tech-direction/synthesis-evaluation.md)

Depends on [ADV-SYNTH-006](ADV-SYNTH-006.md).

**Conditional.** Start only after a recorded 20D go decision. On hold, defer this work.

Expose a versioned `kforth solve --json` coordinator interface with explicit search and verification.

## Behavioral Change

Round-trip a request ID, qualified goal, checked body, hashes and origin. Return a structured error for malformed, excessive, cancelled or unsupported requests and keep stdout machine readable.

## Planned Implementation Tasks

- [ ] Inspect `src/driver/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Frame bounded input and output, separate logs from results, constrain filesystem and network authority to host configuration and honor offline requests.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Request data could act as driver configuration. Disable JSON handling while keeping explicit file commands.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which fields let a coordinator bind a reply to the original goal?
2. Where must the driver separate diagnostics from a JSON response?
3. Why should a request never supply an arbitrary credential source?
4. How would a second request demonstrate a verified cache hit?
