---
advance:
  id: "ADV-RUNTIME-001"
  title: "Interpret checked instructions in Rust"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "core"]
  started_at: "2026-12-17T12:08:32.451152676+00:00"
  implementation_completed_at: 2026-12-17T12:11:57Z
  review_time_estimate_minutes: 38
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 18
  risk_flags: []
  evidence: [tdd:red-green, tests:unit]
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

Interpret checked instructions in Rust.

## Behavioral Change

Execute calls and stack words with stable owners and wrapping integers.

## Planned Implementation Tasks

- [x] Confirm the work branch and inspect affected components.
- [x] Execute calls and stack words with stable owners and wrapping integers.
- [x] Bound resource use even when calls expand exponentially.

## Bug Fixes

No previous release supported this flow.

## Risk + Rollback

Compilation and interpretation could diverge. Disable interpreter execution and retain compiled builds.

## Evidence

- [x] Demonstrate a failing test and its passing rerun.

## CI Evidence Notes

Local evidence only. Remote CI is pending.

## Changes Made

This was a new module with no preparatory refactor. The missing interpreter failed the first test build. All 26 library tests passed after implementing local slots, copy-on-write snapshots and execution limits. The exponential call test hit the budget. The initial limit is documented in [CFUNote](../../../evidence/ADV-RUNTIME-001.json).

## Check for Understanding

- What keeps a reference valid across a swap?
- Why can a nonrecursive definition still exhaust the instruction budget?
