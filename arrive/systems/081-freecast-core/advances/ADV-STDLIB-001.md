---
advance:
  id: "ADV-STDLIB-001"
  title: "Establish opt-in standard modules and numeric helpers"
  system: "081-freecast-core"
  primary_component: "stdlib"
  components: ["stdlib", "checker", "packages"]
  started_at: "2026-12-19T13:09:07Z"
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
  status: in_progress
---

## Objective

[Phase 18](../../../../docs/roadmap.md#phase-18) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-6e-standard-library) · Follows [ADV-HOSTS-013](ADV-HOSTS-013.md)

Grow the kforth-written library without silently changing the names visible to existing programs.

## Behavioral Change

Import a documented numeric module and call its public helpers. Existing code keeps `space`, `spaces` and its own local names.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Inventory primitive and reserved names. Define module selection, versioning and distribution for CLI, REPL and offline compiler alongside `src/checker/standard.kf`.
- [ ] Write a proposed integer clamp helper in kforth under `stdlib/`. Specify operand order, inclusive endpoints, reversed limits and signed extremes with examples.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

An implicit import could shadow user words. Keep new modules opt-in and remove a conflicting public name before release.

## Evidence

- [ ] Check the proposed clamp operation on −2, 5 and 11 between 0 and 10 for 0, 5 and 10. Test both endpoints and document reversed bounds.
- [ ] Run existing programs without imports, including `examples/format.kf`. Show that a private helper cannot be reached by its caller.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which stack value survives when a helper clamps 11 to the inclusive range 0 through 10?
2. How does `src/checker/standard.kf` make `spaces` available today and what changes for an optional module?
3. What existing program could break if a new public helper became globally reserved?
4. How would you decide whether a new numeric operation needs a primitive or can be expressed in kforth?
