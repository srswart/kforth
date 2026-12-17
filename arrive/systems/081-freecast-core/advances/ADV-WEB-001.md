---
advance:
  id: "ADV-WEB-001"
  title: "Expose a browser session through WebAssembly"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "repl", "core", "hosts"]
  started_at: "2026-12-17T12:08:32.451152676+00:00"
  implementation_completed_at: 2026-12-17T12:16:24Z
  review_time_estimate_minutes: 53
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 27
  risk_flags: ["public_api"]
  evidence: [tdd:red-green, tests:e2e]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tdd:
      status: applied
  status: complete
---

## Objective

Expose a browser session through WebAssembly.

## Behavioral Change

Build a Wasm library and exchange UTF-8 input and typed replies.

## Planned Implementation Tasks

- [x] Confirm the work branch and inspect affected components.
- [x] Build a Wasm library and exchange UTF-8 input and typed replies.
- [x] Test state isolation and error reporting in Chromium.

## Bug Fixes

No previous release supported this flow.

## Risk + Rollback

Host memory views can expire. Remove the browser adapter and keep terminal access.

## Evidence

- [x] Demonstrate a failing test and its passing rerun.

## CI Evidence Notes

Local evidence only. Remote CI is pending.

## Changes Made

The browser bridge is a new build target with no preparatory refactor. The test began with a missing static build. Chromium then passed independent sessions, UTF-8 strings, recovery, definitions and oversized input through the compiled Wasm interface. See the [measured transfer sizes](../../../evidence/ADV-WEB-001.json).

## Check for Understanding

- When must JavaScript acquire a fresh view of Wasm memory?
- What isolates two sessions?
