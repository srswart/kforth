---
advance:
  id: "ADV-SYNTH-003"
  title: "Replay bounded proposals and redact repair messages"
  system: "081-freecast-core"
  primary_component: "synth"
  components: ["synth", "checker"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T02:18:20Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
  risk_flags: []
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
      rationale: "The proposer is a new internal interface with one local replay adapter."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-SYNTH-002](ADV-SYNTH-002.md).

Define a bounded proposer request, replayable evidence and a safe repair loop shared by all search methods.

## Behavioral Change

Replay eight failed rounds without changing the session. Confirm a distinctive withheld value never reaches requests or repairs. Rank passing bodies by word count and then original order.

## Implementation Tasks

- [x] Inspected `src/synth` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Record body-only candidates, stage, attempt and seed. Allow public diagnostics with source and loan sites, redact hidden evidence and reject oversized batches before evaluation.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

A failed loan check now points at the conflicting operation and the borrow. A hidden example failure exposes only its stage.

## Risk + Rollback

A repair can reveal an unseen answer. Suppress sensitive feedback and disable affected replay logs until reviewed.

## Evidence

- [x] `cargo test --lib replay` passed, including eight requests with distinctive hidden values, ties and a module-local loan error.
- [x] Verified [Lesson 127](../../../../docs/learning/phase-20c.md#127--what-can-the-next-attempt-learn) and the [host controls](../../../../docs/evaluations/phase-20c.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-SYNTH-003.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`feef348` and `cb171dc` bound batches, rank accepted bodies and redact hidden observations. `acfbc8d` and `82ddc99` distinguish candidate sites from the declaration used for lookup.

## Check for Understanding

1. What does `src/synth/propose.rs` put in a request before the first attempt?
2. Why should the second request omit the changed expected value of example two?
3. Which bytes in `& swap drop` identify the loan and the failing operation, and how can both stay in scope?
4. Which candidate wins among `dup drop`, an empty line and a space, and why?
5. What evidence would you collect to distinguish a rejected 513-body batch from eight unsuccessful rounds?
