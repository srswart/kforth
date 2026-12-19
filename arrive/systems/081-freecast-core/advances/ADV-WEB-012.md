---
advance:
  id: "ADV-WEB-012"
  title: "Connect DOM controls and events to checked words"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "bindings", "checker", "repl", "hosts", "core", "runtime", "syntax", "backend"]
  started_at: "2026-12-18T15:52:42.017335220+00:00"
  implementation_completed_at: 2026-12-19T08:01:32.213037834Z
  review_time_estimate_minutes: 119
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 67
  risk_flags: ["public_api", "concurrency"]
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "No preparatory refactor needed for this change."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 13](../../../../docs/roadmap.md#phase-13) · [Browser boundary](../../../../docs/tech-direction/repl-contract.md#browser-boundary) · Follows [ADV-HOSTS-008](ADV-HOSTS-008.md)

Let the browser host expose selected elements and deliver events to typed kforth handlers.

## Behavioral Change

A click can update a counter and its text label. Reset removes the old handler. A stale event cannot act on a replacement session.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-WEB-012.
- [x] Define a narrow host interface for element handles, text updates and event data. Check the handler effect before registration and keep DOM access on the browser UI thread.
- [x] Dispatch callbacks through the session boundary. Specify event order, failure recovery and listener cleanup on reset and reload.
- [x] Use the Phase 12A task interface for a background calculation. Pass only plain event data. Publish the result on the UI thread after checking the current session.
- [x] Show the counter in the playground and contrast an integer event payload with a host-owned element handle.

## Bug Fixes

None recorded.

## Risk + Rollback

An obsolete listener can mutate the new session or deliver a click twice. Remove registrations on teardown and disable dispatch if the session identity is invalid.

## Evidence

- [x] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [x] From zero, click twice and observe 2 in the stack or stored count and in the label. Reset, register again and require exactly one update per click.
- [x] Reject an incompatible handler. Exercise stale callbacks and missing elements. Check that text containing markup renders literally. Reset during the calculation and verify that a late reply cannot change the label.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work`, the registration probe at 0ccd5b1 rejected the missing UI words and the offline test could not select the counter. `cargo test --test ui` now passes all four tests. The frozen workspace suite and Clippy passed.
- `python3 web/build.py` and `python3 tests/controls.py` passed on offline Chromium 156. Two quick clicks produced 2 in the cell and the label. Reset and re-registration produced 1. A held worker, a captured listener and 32 queued activations could not affect a new session. Markup stayed literal. A missing button and failed division preserved the earlier view.
- The combined change exceeds the red threshold because a runnable browser example crosses the type checker, interpreter and DOM adapter. Review the Rust test and implementation separately at 0ccd5b1 and 5b4de1b, the worker controls and browser interface at c8adebd and 4c91691, then lessons 55–56 and fault controls at c4f68ce. Roll back the controls and event dispatch together, keeping normal sessions and Phase 12A scheduling intact.

## Check for Understanding

1. What is on the stack just before text! during the second click in lesson 55?
2. Why would resolving tick by its original spelling on each click break an imported handler?
3. If the label was staged and the button then disappeared, which state should be visible after failure?
4. How do a saved click listener and a delayed worker reply exercise different reset checks?
5. What would you measure before changing the 32-event queue limit for a slower device?
