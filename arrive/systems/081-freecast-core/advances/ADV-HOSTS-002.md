---
advance:
  id: "ADV-HOSTS-002"
  title: "Check compiler and REPL parity on shared programs"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "web", "repl", "core"]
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

Check compiler and REPL parity on shared programs.

## Behavioral Change

Compare native and browser sessions with compiled examples.

## Planned Implementation Tasks

- [ ] Confirm the work branch and inspect affected components.
- [ ] Compare native and browser sessions with compiled examples.
- [ ] Run negative cases and add the interactive suite to CI.

## Bug Fixes

No previous release supported this flow.

## Risk + Rollback

A shared expectation could mask divergence. Keep independent answers and retain the compiled suite.

## Evidence

- [ ] Demonstrate a failing test and its passing rerun.

## CI Evidence Notes

Local evidence only. Remote CI is pending.

## Changes Made

Implementation pending.

## Check for Understanding

- Which cases cover mutation after release?
- How would an incorrect REPL result fail CI?
