---
advance:
  id: "ADV-REPL-002"
  title: "Run an interactive terminal session"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "core", "hosts"]
  started_at: "2026-12-17T12:08:32.451152676+00:00"
  implementation_completed_at: 2026-12-17T12:14:30Z
  review_time_estimate_minutes: 55
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 23
  risk_flags: ["public_api"]
  evidence: [tdd:red-green, tests:integration]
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

Run an interactive terminal session.

## Behavioral Change

Add kforth repl with prompts, continuation and clean EOF handling.

## Planned Implementation Tasks

- [x] Confirm the work branch and inspect affected components.
- [x] Add kforth repl with prompts, continuation and clean EOF handling.
- [x] Check piped commands and error recovery without Cargo.

## Bug Fixes

No previous release supported this flow.

## Risk + Rollback

CLI dispatch could break builds. Remove the repl command and retain check and build.

## Evidence

- [x] Demonstrate a failing test and its passing rerun.

## CI Evidence Notes

Local evidence only. Remote CI is pending.

## Changes Made

A new terminal module reused the existing driver entry point without preliminary refactoring. Both new tests initially received usage errors. They now pass without Cargo on PATH. A manual session evaluated square, appended through an exclusive borrow, recovered from dup on an owner and returned a length of 11.

## Check for Understanding

- What ends a pending definition?
- How are diagnostics separated from results?
