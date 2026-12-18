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
  risk_flags: ["public_api"]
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

[Phase 13](../../../../docs/roadmap.md#phase-13) · [Browser boundary](../../../../docs/tech-direction/repl-contract.md#browser-boundary) · Follows [ADV-CORE-010](ADV-CORE-010.md)

Let the browser host expose selected elements and deliver events to typed kforth handlers.

## Behavioral Change

A click can update a counter and its text label. Reset removes the old handler. A stale event cannot act on a replacement session.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-WEB-012.
- [ ] Define a narrow host interface for element handles, text updates and event data. Check the handler effect before registration and keep DOM access on the browser UI thread.
- [ ] Dispatch callbacks through the session boundary. Specify event order, failure recovery and listener cleanup on reset and reload.
- [ ] Show the counter in the playground and contrast an integer event payload with a host-owned element handle.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

An obsolete listener can mutate the new session or deliver a click twice. Remove registrations on teardown and disable dispatch if the session identity is invalid.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] From zero, click twice and observe 2 in the stack or stored count and in the label. Reset, register again and require exactly one update per click.
- [ ] Reject an incompatible handler. Exercise stale callbacks and missing elements. Check that text containing markup renders literally.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. Which two updates should the DOM show after two clicks from zero?
2. Where does a browser event become typed input for the checker and runtime?
3. After resetting and reloading, a single click adds two. Which registration lifetime would you inspect?
4. Which part of an event could a future worker consume without receiving a live DOM handle?
