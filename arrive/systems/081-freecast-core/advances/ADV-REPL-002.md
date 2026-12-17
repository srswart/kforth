---
advance:
  id: "ADV-REPL-002"
  title: "Run an interactive terminal session"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "core", "hosts"]
  started_at: "2026-12-17T12:08:32.451152676+00:00"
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

Run an interactive terminal session.

## Behavioral Change

Add kforth repl with prompts, continuation and clean EOF handling.

## Planned Implementation Tasks

- [ ] Confirm the work branch and inspect affected components.
- [ ] Add kforth repl with prompts, continuation and clean EOF handling.
- [ ] Check piped commands and error recovery without Cargo.

## Bug Fixes

No previous release supported this flow.

## Risk + Rollback

CLI dispatch could break builds. Remove the repl command and retain check and build.

## Evidence

- [ ] Demonstrate a failing test and its passing rerun.

## CI Evidence Notes

Local evidence only. Remote CI is pending.

## Changes Made

Implementation pending.

## Check for Understanding

- What ends a pending definition?
- How are diagnostics separated from results?
