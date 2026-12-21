---
advance:
  id: "ADV-REPL-006"
  title: "Inspect and solve goals transactionally in the terminal"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "synth", "core"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T02:18:20Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
  risk_flags: ["public_api"]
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
      rationale: "The existing prompt already stages input before committing a session."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-CORE-016](ADV-CORE-016.md).

Expose `goals`, `solve limit` and `see limit` as explicit session operations.

## Behavioral Change

Inspect an open goal, accept a body and execute it. Exhaust another search and verify the stack, definitions, tokens and prior accepted word are unchanged.

## Implementation Tasks

- [x] Inspected `src/repl/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Check existing `solve` and `goals` definitions for collisions and document the dispatch rule. Never silently redirect a valid expression to search. Keep incomplete goal state separate from the executable dictionary. Reuse the submission transaction for final publication and display proposer, attempts and origin.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Loading a verified project now retains its accepted definitions even when examples accompany them. Failed search preserves execution tokens.

## Risk + Rollback

A failed replacement could invalidate earlier tokens. Discard pending changes and restore the last committed dictionary.

## Evidence

- [x] `cargo test --test repl` and `cargo test --test projects project_inspection` passed, including the prompt collision and failed-search controls.
- [x] Verified [Lesson 131](../../../../docs/learning/phase-20c.md#131--what-survives-a-failed-search) and the [host controls](../../../../docs/evaluations/phase-20c.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-REPL-006.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`77b294d` and `fbc1147` keep drafts apart from callable words, honor existing command names, expose provenance and load verified project definitions.

## Check for Understanding

1. What do `goals` and `see g` reveal before and after accepting `g`?
2. Where does a draft become callable in `src/repl/goals.rs`?
3. Why could loading a project as a temporary test submission lose the definitions needed by `main`?
4. With a user word `: solve ( i32 -- i32 ) 2* ;` and a saved 7, what should `solve 8` do?
5. How would you demonstrate that a failed replacement preserved a saved execution token as well as its displayed stack slot?
