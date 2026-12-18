---
advance:
  id: "ADV-CORE-010"
  title: "Load reusable libraries consistently across hosts"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "checker", "repl", "web", "hosts"]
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

[Phase 12](../../../../docs/roadmap.md#phase-12) · [Current name rules](../../../../docs/tech-direction/prototype-contract.md#phase-6a-names-and-comments) · Follows [ADV-SYNTAX-007](ADV-SYNTAX-007.md)

Reuse a checked library across programs without copying its source into every caller.

## Behavioral Change

The same set of explicitly supplied module sources works in a terminal and a browser. A failed import leaves the previous interactive dictionary usable.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CORE-010.
- [ ] Define how the CLI and browser supply a closed set of sources. Report missing modules, duplicate identities and cycles with an import path.
- [ ] Load dependencies in a deterministic order and publish the dictionary only after the entire import succeeds. Preserve the standard library and existing single-file path.
- [ ] Provide two callers of one shared module and teach how to diagnose a broken dependency.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A partial import may expose new words after a failure. Discard the candidate module set and retain the last successful session.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] Compare both callers on all five paths. Verify that two modules importing the same dependency resolve one definition.
- [ ] Try a missing source and a dependency cycle. Check the reported path, then run a saved token from the previous dictionary.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. If A and B both import C, how many copies of C should the dictionary contain?
2. Which steps must finish before the REPL can publish a newly imported word?
3. What path would explain a cycle from A through B back to A?
4. How could an offline browser load the same module set as the CLI without relying on browser filesystem paths?
