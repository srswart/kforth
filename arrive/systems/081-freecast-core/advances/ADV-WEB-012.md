---
advance:
  id: "ADV-WEB-012"
  title: "Connect DOM controls and events to checked words"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "bindings", "checker", "repl", "hosts", "core"]
  started_at: "2026-12-18T15:52:42.017335220+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api", "concurrency"]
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

[Phase 13](../../../../docs/roadmap.md#phase-13) · [Browser boundary](../../../../docs/tech-direction/repl-contract.md#browser-boundary) · Follows [ADV-HOSTS-008](ADV-HOSTS-008.md)

Let the browser host expose selected elements and deliver events to typed kforth handlers.

## Behavioral Change

A click can update a counter and its text label. Reset removes the old handler. A stale event cannot act on a replacement session.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-WEB-012.
- [ ] Define a narrow host interface for element handles, text updates and event data. Check the handler effect before registration and keep DOM access on the browser UI thread.
- [ ] Dispatch callbacks through the session boundary. Specify event order, failure recovery and listener cleanup on reset and reload.
- [ ] Use the Phase 12A task interface for a background calculation. Pass only plain event data. Publish the result on the UI thread after checking the current session.
- [ ] Show the counter in the playground and contrast an integer event payload with a host-owned element handle.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

An obsolete listener can mutate the new session or deliver a click twice. Remove registrations on teardown and disable dispatch if the session identity is invalid.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] From zero, click twice and observe 2 in the stack or stored count and in the label. Reset, register again and require exactly one update per click.
- [ ] Reject an incompatible handler. Exercise stale callbacks and missing elements. Check that text containing markup renders literally. Reset during the calculation and verify that a late reply cannot change the label.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. Starting at zero, what should the label show after two clicks, a reset and one more click?
2. Which parts of a click can cross the Phase 12A task boundary, and where must the label update run?
3. How would you distinguish a duplicated event listener from a late worker reply after reset?
4. If a handler hides a DOM handle inside a record, which earlier check should reject sending it to a worker?
