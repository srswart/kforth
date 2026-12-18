---
advance:
  id: "ADV-WEB-005"
  title: "Teach and verify Phase 6A in the playground and across hosts"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "hosts", "core"]
  started_at: "2026-12-18T04:16:09.351168769+00:00"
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

Make the new vocabulary discoverable and verify that the editor and console teach the checked rules. See the [Phase 6A contract](../../../../docs/tech-direction/prototype-contract.md).

## Behavioral Change

The playground includes an executable stack example, highlighting, guide and matching dictionary help. Lessons and public practice cover prediction, repair and generation.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-WEB-005.
- [ ] Extend the editor and guide for names, comments and stack operations.
- [ ] Run a new fixture on every execution path and compare errors.
- [ ] Publish and verify separate practice prompts and solutions.

## Bug Fixes

None recorded.

## Risk + Rollback

Editor coloring may disagree with parsing. Commutative operations can hide a wrong shuffle.

Revert the new starter and highlighting while keeping tests for the underlying language.

## Evidence

- [ ] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [ ] Verify browser, native, WASI, terminal and offline touch cases and a deliberately wrong answer.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- How do we distinguish comments from strings?
- What makes a shuffle visible?
- Which check catches the wrong exported name?
- How is a rejected command distinguished from a no-op?
