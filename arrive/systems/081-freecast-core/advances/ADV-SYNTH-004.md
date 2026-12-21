---
advance:
  id: "ADV-SYNTH-004"
  title: "Enumerate short bodies by effect in a stable order"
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
      rationale: "A dedicated iterator can use the existing checked vocabulary without restructuring the checker."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-SYNTH-003](ADV-SYNTH-003.md).

Find short offline candidates by stack effect and stable shortest-first enumeration through six words.

## Behavioral Change

Resolve the restricted ordered interval goal repeatably. Keep two equal-looking prefixes distinct when their return stacks differ. Report exhausted search without claiming impossibility.

## Implementation Tasks

- [x] Inspected `src/synth` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Bounded the frontier and checked both stack heights in stable vocabulary order. Kept alternatives distinct until the ordinary checker could verify types and ownership.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Separating the overloads of `len` restored `& len nip` to enumeration.

## Risk + Rollback

Over-pruning loses valid programs. Retain a small unpruned comparison mode for controls and disable an unsound optimization.

## Evidence

- [x] `cargo test --lib enumerate_balanced` and `cargo test --lib overloads_and_return_states` passed. The reference checker covered 1,093 sequences.
- [x] Verified [Lesson 128](../../../../docs/learning/phase-20c.md#128--two-stacks-in-a-breadth-first-search) and the [host controls](../../../../docs/evaluations/phase-20c.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-SYNTH-004.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`55448ab` and `6ef240b` enumerate in stable length order with bounded queues. `f443683` and `d3ad47d` cover overloaded words and compare a small vocabulary exhaustively. Heights prune impossible paths. Full candidates go through typed ownership checking without merging observationally similar states.

## Check for Understanding

1. Trace both stacks after every word in `>r max r> min` on input `99 0 10`. Which slot survives?
2. Why is `>r max` worth extending even though the output height is correct?
3. What prevents an unbalanced prefix from becoming a candidate in `src/synth/enumerate.rs`?
4. If replay accepts `& len nip` but enumeration misses it, how can the overload table help isolate the fault?
5. How would you test that a new pruning rule preserves both stacks across all sequences through length four?
