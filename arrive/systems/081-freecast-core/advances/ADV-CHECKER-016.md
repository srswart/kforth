---
advance:
  id: "ADV-CHECKER-016"
  title: "Check which values and words can enter a task"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "bindings", "core", "hosts"]
  started_at: "2026-12-18T16:05:58.388074079+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["concurrency", "public_api"]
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

[Phase 12A](../../../../docs/roadmap.md#phase-12a) · [Concurrency design](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-CORE-010](ADV-CORE-010.md)

Use Phase 11 field types and Phase 12 name resolution to decide whether a worker can run in isolation.

## Behavioral Change

An integer or an owned string can move into a checked worker. A live borrow, a session cell and a record containing either are ineligible. A private helper that touches mutable module storage also makes its caller ineligible.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CHECKER-016.
- [ ] Specify transfer rules for input and output types. Inspect nested fields and concrete generic arguments separately from copy permission.
- [ ] Walk resolved calls, including private helpers and every possible execution token target. Reject unknown effects and point to the first forbidden operation.
- [ ] Show why a pure stack signature alone cannot certify a worker. Keep staging and worker permissions independent.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Inspecting only the outer type or public signature could expose state. Reject unproven transfers and keep ordinary calls available.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] Accept a worker that moves a record owning text. Reject moving it while a loan is live and reject a record that contains a cell.
- [ ] Give two words identical effects. Make one call a private helper that reads a variable. Reject spawning it, including through a token choice.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. Who owns the string after its enclosing record moves to a worker?
2. How can the checker reach a private helper from a public token target?
3. Why could a copyable cell still be unsafe to transfer?
4. What happens if only one of two possible token targets prints to the console?
