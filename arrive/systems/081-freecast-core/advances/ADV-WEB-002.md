---
advance:
  id: "ADV-WEB-002"
  title: "Build the browser playground"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "repl", "hosts"]
  started_at: "2026-12-17T12:08:32.451152676+00:00"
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
  facets: [software]
  work_products: [production_code]
  status: planned
---

## Objective

Build the browser playground.

## Behavioral Change

Add the editor, console history, live stack and searchable dictionary.

## Planned Implementation Tasks

- [ ] Confirm the work branch and inspect affected components.
- [ ] Add the editor, console history, live stack and searchable dictionary.
- [ ] Exercise example runs, recovery and reset on desktop and mobile.

## Bug Fixes

No previous release supported this flow.

## Risk + Rollback

UI state could drift. Revert static assets together and retain the Wasm interface.

## Evidence

- [ ] Demonstrate a failing test and its passing rerun.

## CI Evidence Notes

Local evidence only. Remote CI is pending.

## Changes Made

Implementation pending.

## Check for Understanding

- Which action replaces the current session?
- How does the console display untrusted text?
