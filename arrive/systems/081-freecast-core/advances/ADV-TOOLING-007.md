---
advance:
  id: "ADV-TOOLING-007"
  title: "Navigate open goals and accepted body origins in Zed"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "core", "synth", "syntax"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T02:18:20Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
  risk_flags: ["concurrency"]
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
      rationale: "The language server already tracks document revisions and definition locations."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-CORE-015](ADV-CORE-015.md), [ADV-TOOLING-006](ADV-TOOLING-006.md).

Show unresolved and stale goals and navigate from a verified word to its source and lock origin.

## Behavioral Change

Open a missing solution in Zed, locate the solve hint and reload an accepted lock. Invalidate it with an unsaved example edit without running search.

## Implementation Tasks

- [x] Inspected `src/tooling/lsp` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Track source and lock revisions together. Reuse compiler diagnostics, expose safe origin metadata and avoid executing arbitrary code on passive editor reads.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Either document can invalidate body navigation. Only an explicit test request performs executable verification.

## Risk + Rollback

A stale origin can mislead reviewers. Clear resolved decorations on any uncertain revision and preserve ordinary navigation.

## Evidence

- [x] `cargo test --test lsp solution_document`, extension tests, WASI extension build and local grammar checks passed. A live Zed installation was unavailable.
- [x] Verified [Lesson 133](../../../../docs/learning/phase-20c.md#133--what-can-an-editor-promise) and the [host controls](../../../../docs/evaluations/phase-20c.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-TOOLING-007.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`e12daf9` and `c0eb9f9` connect a sibling lock to the source snapshot and surface the solve hint, declaration and candidate location. Updated the local Zed grammar and highlights.

## Check for Understanding

1. Which URI identifies the lock beside `file:///lab/goal.kf`?
2. Where in `src/tooling/mod.rs` does the server obtain the second definition location?
3. Why can a static hover stay plausible after the behavior of a helper changes?
4. What would you inspect if the CLI finds the lock but Zed still shows an open goal?
5. How would you test an edit arriving after the test command was offered but before execution?
