---
advance:
  id: "ADV-CHECKER-010"
  title: "Declare typed constants and mutable cells"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "runtime", "backend", "repl", "core", "hosts"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T11:27:50.354115831Z
  review_time_estimate_minutes: 77
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 41
  risk_flags: [public_api]
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "No preparatory refactor needed for this change."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 7](../../../../docs/roadmap.md#phase-7) · [Ownership model](../../../../docs/solution-intent.md#how-the-stack-enforces-ownership) · Depends on [ADV-CORE-006](ADV-CORE-006.md)

Give source programs named typed storage with explicit reads and writes. Start with integer cells and distinguish constant values from mutable locations.

## Behavioral Change

A constant can be read but cannot be assigned. A cell retains its last valid write within a running program. A location cannot be manufactured by pushing an integer.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CHECKER-010.
- [x] Choose declaration, initialization and access syntax. Specify type, visibility, shadowing and initialization order alongside the existing dictionary rules.
- [x] Record mutability and value type in `src/checker`. Reject writes to constants, wrong types, invalid references and values used as locations.
- [x] In `src/runtime` and `src/backend` implement per-program storage with scoped access. Keep the existing host integer interface and avoid unrestricted mutable globals.

## Bug Fixes

None recorded.

## Risk + Rollback

A location represented as a plain integer would bypass the checker. Withdraw the declaration and access forms together and retain existing word resolution.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Initialize a constant to 7 and a cell to 3. Read both, add and store into the cell. The next read gives 10 and the constant stays 7.
- [x] Reject a string assigned to the integer cell, a write to the constant, a duplicate declaration and a raw integer passed as a location. Verify original definition spans.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- At `8ca2936` the REPL rejected the declaration program. The [typed cell contract](../../../../docs/tech-direction/storage.md#constants-and-variables) covers postfix declarations, visibility, types and initialization. Tests now distinguish values from locations and check the original error span.
- 126 Rust tests and strict Clippy passed. Native and WASI returned 10. The terminal read 10 and 7. Two separate Node Wasm instances produced 3, 10, 10, 7, 3, 17 and 3 from interleaved probes. The [notes](../../../evidence/ADV-CHECKER-010.json) explain the parser experiment and the first shared probe.

## Check for Understanding

1. What remains after `88 total @ bonus + total !` with the two declarations in `cells.kf`? What does `total @ bonus` add?
2. Why can the parser choose a declaration constructor before reading the name? What Rust type can hold either constructor?
3. Which types reach `!` in `42 bonus !` and `42 total !`? Why does even slot zero reject a raw integer?
4. Which initializer spans and name spans should the parser retain when a comment separates the literal and keyword?
5. Why does the parity fixture call `restart` before the other exports? How would you prove that another Wasm instance still holds 3?
