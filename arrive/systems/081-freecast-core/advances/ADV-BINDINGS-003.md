---
advance:
  id: "ADV-BINDINGS-003"
  title: "Expose one additional portable Rust crate through a reviewed word"
  system: "081-freecast-core"
  primary_component: "bindings"
  components: ["bindings", "core", "checker", "runtime", "backend", "web", "repl"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["new_dependency"]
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

[Phase 9](../../../../docs/roadmap.md#phase-9) · [Rust integration](../../../../docs/solution-intent.md#portability-and-rust-integration) · Depends on [ADV-CORE-008](ADV-CORE-008.md)

Exercise the entire binding process with a real third-party crate and a small, independently testable operation.

## Behavioral Change

A kforth program can call a new word in compiled programs and both interactive engines. A proposed example computes an IEEE CRC-32 checksum of borrowed UTF-8 text and returns the 32 result bits in an i32 cell.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-BINDINGS-003.
- [ ] Compare candidate crates for portability, maintenance, licenses, feature costs and unsafe or build-time code. Record the decision and exact version in `docs/tech-direction/`. If another operation is chosen, update the demonstration and independent checks together.
- [ ] Describe the word, stack effect, error behavior, cost and target support. For the checksum example define the bytes, CRC variant and signed display of the returned bits. Use a shared loan and preserve the owner.
- [ ] Add the reviewed dependency, lock changes and a shared Rust wrapper. Update component selectors for new paths. Connect the descriptor, checker, interpreter, generated Rust, browser build and dictionary help.
- [ ] Add a small `.kf` example, an ownership trace and a repair exercise. Show how to reuse the original value and diagnose an invalid call. Record the new practice prompt, separate answer and any qualifying CFUNotes.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A target-specific default feature could silently introduce a host import or change the calculation. Remove the new registration, wrapper and dependency as a unit and rerun the existing image and arithmetic examples.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Compare the new word with trusted results for empty and nonempty inputs. Reuse the owner after the call and inspect `see` in both REPLs. Record the artifact size impact.
- [ ] Check a missing loan and a conflicting exclusive loan. Try to name an unregistered crate operation and verify that it fails during checking.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. For a checksum that consumes a shared loan, what is left immediately after the call and how could you reuse the original text?
2. Which files decide whether an operation is legal, which Rust code runs and which package Cargo builds?
3. Why could using the number of Unicode characters as the byte count pass an ASCII test and fail for accented text?
4. If a candidate requires filesystem access on one target, how would you decide whether it fits the portable binding contract?
