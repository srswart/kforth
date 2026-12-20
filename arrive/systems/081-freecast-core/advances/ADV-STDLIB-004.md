---
advance:
  id: "ADV-STDLIB-004"
  title: "Provide deterministic string-keyed maps"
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

[Phase 18](../../../../docs/roadmap.md#phase-18) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-11-records-and-generic-words) · Follows [ADV-STDLIB-003](ADV-STDLIB-003.md), [ADV-STDLIB-002](ADV-STDLIB-002.md)

Support bounded lookup, insertion, replacement and removal while preserving one owner for each stored value.

## Behavioral Change

Programs can distinguish a missing key from a stored zero and observe a documented order when iterating.

Proposed `map: Scores i32 ;` declares a bounded, insertion-ordered sequence of private entries. `Scores.put` consumes an owned key and value, replaces in place or appends. `has?` distinguishes a miss from zero. `get` can only copy a copyable value. `remove` moves any supported value out. Missing reads or removals fail. `key-at` copies a key for iteration. Shared and exclusive operations end their input loans.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Specify exact UTF-8 key equality, insertion order, replacement policy and missing-key effects. Start with a sequence of checked entries and measure its work bound.
- [ ] Implement the public words and any required resource accounting on all targets. Trace replacement and removal for values that contain owners.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

An overwritten entry could leak or duplicate a value. Keep the entry implementation private and disable replacement on failed ownership checks.

## Evidence

- [ ] Insert two keys, replace the first and verify count, iteration order and new value. Remove a record and use its string once.
- [ ] Test a stored zero versus absence, distinct Unicode byte sequences, capacity exhaustion and a conflicting mutation during lookup.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. After inserting A, then B, then replacing A, what should the size and iteration order be?
2. Where does a sequence of key-value records need an extra equality check before insertion?
3. How could returning zero for every miss lose information in a frequency table?
4. What should a documented change to key normalization do to existing maps?
