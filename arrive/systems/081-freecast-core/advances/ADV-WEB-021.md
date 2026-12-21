---
advance:
  id: "ADV-WEB-021"
  title: "Enumerate goals locally in a cancellable browser worker"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "synth", "repl"]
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
      rationale: "The browser already has disposable compiler workers and revision checks."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-REPL-006](ADV-REPL-006.md), [ADV-WEB-020](ADV-WEB-020.md).

Let an offline browser enumerate a goal locally without any HTTP proposer or key handling.

## Behavioral Change

With network blocked, solve the restricted goal, view its provenance and run the result. Cancel a second search, edit the source and discard any late answer.

## Implementation Tasks

- [x] Inspected `src/web/compiler.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Pass bounded in-memory requests to a disposable worker. Preserve prior session and downloaded modules on failure. Test touch controls and explicit lock import or export.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

A cancelled or delayed result cannot enable export for a new edit. A rejected import preserves the prior console.

## Risk + Rollback

An old worker might install a stale body. Disable browser search and keep local test execution.

## Evidence

- [x] `python3 tests/browser.py` passed the offline touch and delayed-delivery controls. The downloaded playground also passed at 320 and 1280 pixels.
- [x] Verified [Lesson 132](../../../../docs/learning/phase-20c.md#132--which-browser-result-is-current) and the [host controls](../../../../docs/evaluations/phase-20c.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-WEB-021.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`45bacb8` and `d4eb4f9` add Solve, import and export, check imported bytes in a disposable worker and bind results to the editor revision.

## Check for Understanding

1. Which body does the playground select and what does `main` leave on the stack?
2. Where does `web/compiler.js` detach the current solution when the source changes?
3. What could a delayed result do if the revision check were removed?
4. How would you measure the browser cost of the embedded direct verifier independently of base64 wrapping?
5. Which sequence of taps would distinguish a stale lock rejection from an empty console reset?
