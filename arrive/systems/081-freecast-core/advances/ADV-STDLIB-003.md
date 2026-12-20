---
advance:
  id: "ADV-STDLIB-003"
  title: "Introduce bounded typed sequences with move semantics"
  system: "081-freecast-core"
  primary_component: "stdlib"
  components: ["stdlib", "checker", "runtime", "backend"]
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

[Phase 18](../../../../docs/roadmap.md#phase-18) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-11-records-and-generic-words) · Follows [ADV-STDLIB-001](ADV-STDLIB-001.md)

Define an owned collection with a single checked element type and explicit capacity and work limits.

## Behavioral Change

Store integers or owned records, inspect length through a loan and remove a value by moving it out exactly once.

Proposed `sequence: Labels Label ;` introduces a nominal type and constructor taking a capacity. `Labels.push` and `Labels.pop` consume exclusive loans. `len` and `Labels.capacity` consume shared loans. `Labels.at` reads a copyable item through a shared loan. The sequence owns each inserted value until removal or disposal.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Define proposed construction, insertion, access and removal effects. Fit removal to the current one-result convention using a checked record or a temporary exclusive loan.
- [ ] Represent element identity, nested ownership and cleanup in the checker, interpreter and both emitters. Specify behavior for cloning, transfer and retained-state budgets.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Relocation during a live loan can invalidate an element. Reject conflicting operations and keep sequence support opt-in until all targets agree.

## Evidence

- [ ] Store 3 and 7, remove 7 and observe length 1. Move a record containing a string through a sequence and recover the exact bytes once.
- [ ] Reject mixed element types, illegal copies and mutation across a live loan. Test empty removal, capacity failure and reuse after failure.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. After moving two owned labels into a sequence and removing the last, who owns each string?
2. Which record and specialization checks can supply the element identity for a sequence?
3. Why might returning a reference and then growing the sequence invalidate that reference?
4. How should a task transfer budget account for a sequence containing records with nested strings?
