---
advance:
  id: "ADV-HOSTS-013"
  title: "Exercise the browser compiler offline and on narrow screens"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "web"]
  started_at: "2026-12-19T13:08:22Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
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
  facets: [quality]
  work_products: [test_automation]
  status: in_progress
---

## Objective

[Phase 17](../../../../docs/roadmap.md#phase-17) · [Design reference](../../../../docs/tech-direction/repl-contract.md#browser-boundary) · Follows [ADV-WEB-018](ADV-WEB-018.md)

Prove the complete edit, diagnose, compile, run and download cycle on both supported playground distributions.

## Behavioral Change

A laptop or phone-sized viewport can finish the workflow with network access disabled after loading.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Extend `tests/browser.py` for static hosting and the single-file build from `web/build.py`. Include touch-sized controls, keyboard navigation and long diagnostics.
- [ ] Record requests and artifacts. Exercise stale builds, worker interruption, independent download execution and recovery of a prior console definition.

## Bug Fixes

No defect recorded at planning time.

## Automation Design and Oracle

Drive visible controls and compare typed results, exact output and exported bytes to independent fixtures. Observe console state before and after the workflow.

## Test Data and Environment

Use fresh browser profiles, desktop and narrow touch viewports, local static hosting and a standalone HTML file. Keep inputs inside the repository.

## Control Validation

Inject a denied request, deliver an out-of-date response and hide the primary action in separate harness controls. Require each corresponding assertion to fail.

## Stability and Operations

Use explicit UI state and bounded waits. Capture the first failed interaction, viewport and browser version. Release workers and temporary downloads between cases.

## Risk + Rollback

A cached dependency can hide an online requirement. Repeat in clean contexts and retain the previous playground distribution if either build fails.

## Evidence

- [ ] Complete the workflow at desktop and phone widths in both distributions. Run the downloaded module independently with networking disabled.
- [ ] Detect an unexpected request, an obsolete download and an inaccessible control. Document which checks used emulation and any physical-device results separately.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which stack and output values belong to the console after a compiled report prints 7?
2. Where should `tests/browser.py` start blocking requests for each distribution?
3. How can a warm browser cache hide a dependency on a network fetch?
4. What additional evidence would justify claiming support for a specific phone browser?
