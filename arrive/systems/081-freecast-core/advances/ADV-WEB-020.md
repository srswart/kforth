---
advance:
  id: "ADV-WEB-020"
  title: "Run tests and laws in the offline playground"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "runtime", "repl"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T01:13:15Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 110
  risk_flags: ["concurrency", "public_api"]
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
      rationale: "The existing isolated compiler job already owned cancellation and request IDs. The new path carries test data through it."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-CORE-014](ADV-CORE-014.md), [ADV-WEB-019](ADV-WEB-019.md).

Show test outcomes, contract locations and law counterexamples in the offline playground.

## Behavioral Change

Run a failing law offline, follow its span, copy the seed and reproduce its reduced tuple. Cancel a busy run and confirm the previous session remains usable.

## Implementation Tasks

- [x] Inspected `src/web/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Use isolated work in `web/` and discard results for obsolete editor revisions. Test keyboard navigation and narrow screens.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

The original worker regression failed at the missing Test action. Edits, replacement, cancellation and late replies now leave the console intact.

## Risk + Rollback

Late worker replies can describe a different file. Hide the run action and leave normal compilation available.

## Evidence

- [x] `python3 -u tests/browser.py` passed the real offline worker and mobile checks. A standalone replay at 320 and 1280 pixels kept 12 and returned 13 after cancellation.
- [x] Verified [Lesson 119](../../../../docs/learning/phase-20b.md#119--which-revision-owns-a-result) and the [host controls](../../../../docs/evaluations/phase-20b.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-WEB-020.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 368 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20b.md) records the environment and limits. The combined phase scored 110 at `9742615` relative to `c869a31`. Review the focused commits below separately. The order keeps one language change traceable across the shared checker, interpreter and both emitters.

## Changes Made

Added Test, clickable failure and call locations, seed copy and replay, accessible Stop and an editable example. Reports belong to one project revision and use a separate Wasm instance. See `173d80c` and `2af86d8`.

## Check for Understanding

1. What stack should the console show after the lesson’s cancelled test and `1 +`?
2. Where does `web/compiler.js` reject a result after another request starts?
3. What would break if the playground called the active REPL to execute edited laws?
4. How can a student reproduce a counterexample when the browser denies clipboard writes?
5. Why can the first link select an ordinary assertion while a later link selects the contract?
