---
advance:
  id: "ADV-CHECKER-010"
  title: "Declare typed constants and mutable cells"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "runtime", "backend", "repl", "core", "hosts"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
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

[Phase 7](../../../../docs/roadmap.md#phase-7) · [Ownership model](../../../../docs/solution-intent.md#how-the-stack-enforces-ownership) · Depends on [ADV-CORE-006](ADV-CORE-006.md)

Give source programs named typed storage with explicit reads and writes. Start with integer cells and distinguish constant values from mutable locations.

## Behavioral Change

A constant can be read but cannot be assigned. A cell retains its last valid write within a running program. A location cannot be manufactured by pushing an integer.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CHECKER-010.
- [ ] Choose declaration, initialization and access syntax. Specify type, visibility, shadowing and initialization order alongside the existing dictionary rules.
- [ ] Record mutability and value type in `src/checker`. Reject writes to constants, wrong types, invalid references and values used as locations.
- [ ] In `src/runtime` and `src/backend` implement per-program storage with scoped access. Keep the existing host integer interface and avoid unrestricted mutable globals.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A location represented as a plain integer would bypass the checker. Withdraw the declaration and access forms together and retain existing word resolution.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Initialize a constant to 7 and a cell to 3. Read both, add and store into the cell. The next read gives 10 and the constant stays 7.
- [ ] Reject a string assigned to the integer cell, a write to the constant, a duplicate declaration and a raw integer passed as a location. Verify original definition spans.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What remains on the data stack after a successful write if the operation consumes its value and location?
2. What information must `src/checker` retain beyond the stored value’s type?
3. How would the checker distinguish reading the number 7 from trying to write through it?
4. What should a second instance see before its first write to the cell?
