---
advance:
  id: "ADV-CHECKER-015"
  title: "Check generic words against concrete stack types"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "backend", "runtime", "repl", "web", "hosts", "core"]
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

[Phase 11](../../../../docs/roadmap.md#phase-11) · [Ownership model](../../../../docs/solution-intent.md#how-the-stack-enforces-ownership) · Follows [ADV-CHECKER-014](ADV-CHECKER-014.md)

Let one word describe a stack effect using a type parameter while preserving the caller’s ownership rules.

## Behavioral Change

A generic identity word can return the input integer or move a record back to the caller. A body that duplicates its input needs a copyable type.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CHECKER-015.
- [ ] Define how type parameters bind to inputs and results. Resolve each call against its concrete types and report incompatible bindings at the call.
- [ ] Check the body for each supported instantiation. Preserve ownership across calls and bound specialization work. Show the chosen effect in both REPLs.
- [ ] Demonstrate a single definition used at two types in the playground and extend the learning exercises.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Reusing the integer body for a noncopyable record could hide an illegal copy. Disable reuse if a cold check and a cached check disagree.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] Call the same identity word on an integer and a record with an owned string. Preserve the caller’s stack prefix and read the returned text on all five paths.
- [ ] Try a generic body using `dup drop` with both types in both orders. Reject the noncopyable case and keep earlier definitions usable.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. If the caller has 99 below a record, which cells survive a generic identity call?
2. Which information must the checker carry from a concrete argument to the generic result?
3. Why can `dup drop` fail even when its final stack height matches the declaration?
4. Which two calls would detect a cache keyed only by word name?
