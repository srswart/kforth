---
advance:
  id: "ADV-RUNTIME-001"
  title: "Interpret checked instructions in Rust"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "core"]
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

Interpret checked instructions in Rust.

## Behavioral Change

Execute calls and stack words with stable owners and wrapping integers.

## Planned Implementation Tasks

- [ ] Confirm the work branch and inspect affected components.
- [ ] Execute calls and stack words with stable owners and wrapping integers.
- [ ] Bound resource use even when calls expand exponentially.

## Bug Fixes

No previous release supported this flow.

## Risk + Rollback

Compilation and interpretation could diverge. Disable interpreter execution and retain compiled builds.

## Evidence

- [ ] Demonstrate a failing test and its passing rerun.

## CI Evidence Notes

Local evidence only. Remote CI is pending.

## Changes Made

Implementation pending.

## Check for Understanding

- What keeps a reference valid across a swap?
- Why can a nonrecursive definition still exhaust the instruction budget?
