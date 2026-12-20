---
advance:
  id: "ADV-SYNTH-003"
  title: "Replay bounded proposals and redact repair messages"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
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

Depends on [ADV-SYNTH-002](ADV-SYNTH-002.md).

Define a bounded proposer request, replayable evidence and a safe repair loop shared by all search methods.

## Behavioral Change

Replay eight failed rounds without changing the session. Confirm a distinctive withheld value never reaches requests or repairs. Rank passing bodies by word count and then original order.

## Planned Implementation Tasks

- [ ] Inspect `src/synth` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Record body-only candidates, stage, attempt and seed. Allow public diagnostics with source and loan sites, redact hidden evidence and reject oversized batches before evaluation.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A repair can reveal an unseen answer. Suppress sensitive feedback and disable affected replay logs until reviewed.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which candidate wins if the second and fourth are equally short successes?
2. Where should a withheld mismatch lose its expected and actual values?
3. Why would replaying only the final winner conceal a selection bug?
4. How can a stream of empty proposals exhaust a bounded run?
