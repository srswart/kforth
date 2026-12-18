---
advance:
  id: "ADV-CHECKER-014"
  title: "Define named records and check ownership of their fields"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "runtime", "backend", "repl", "core", "hosts"]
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

[Phase 11](../../../../docs/roadmap.md#phase-11) · [Ownership model](../../../../docs/solution-intent.md#how-the-stack-enforces-ownership) · Follows [ADV-WEB-011](ADV-WEB-011.md)

Let a program name a collection of fields and pass it as one typed stack value.

## Behavioral Change

A caller can construct a point from two integers, pass it to a word and read back the coordinates. Two types with the same field layout keep distinct identities.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CHECKER-014.
- [ ] Specify declaration, construction and field access with explicit stack effects. Diagnose unknown fields and duplicate names at their source locations.
- [ ] Check moves and outstanding loans when constructing, using or dropping a record. Derive copy permission from every field. Implement the checked operations in the interpreter and Rust emitter.
- [ ] Document the stack before and after construction. Contrast a point with a record that owns a string.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Treating equal layouts as equal types could accept a size where a point is required. Keep record support isolated from existing scalar rules and withdraw the new forms if identity checks fail.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] Pack x = 3 and y = 7, then compute 10x + y. Expect 37 on each portable path. Reject a size with the same layout.
- [ ] Reject copying a record containing a string and moving a borrowed field into a record. Check that the original owner survives a rejected submission.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. What remains on the stack when the top two cells of `99 3 7` form a point?
2. Where should the checker distinguish a point from a size before either reaches the interpreter?
3. Why would a trial with x = y miss a reversed field order? Which result would expose it for (3, 7)?
4. How should adding an owned string to an otherwise copyable nested record affect `dup`?
