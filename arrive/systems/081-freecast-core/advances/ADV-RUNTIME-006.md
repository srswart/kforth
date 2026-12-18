---
advance:
  id: "ADV-RUNTIME-006"
  title: "Add owned buffers with checked indexed reads and writes"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "syntax", "backend", "core", "hosts"]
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

[Phase 7](../../../../docs/roadmap.md#phase-7) · [Ownership model](../../../../docs/solution-intent.md#how-the-stack-enforces-ownership) · Depends on [ADV-CHECKER-010](ADV-CHECKER-010.md)

Provide managed byte storage using the established owner and loan model. Make length, initialization, index and byte ranges explicit.

## Behavioral Change

An owner may lend a buffer for reading or exclusive mutation. Invalid sizes, indices and byte values fail predictably. Releasing an owner frees its storage once.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-RUNTIME-006.
- [ ] Define the buffer type, allocation, length, access and release effects. Specify any explicit clone behavior, byte initialization and failure conditions.
- [ ] Track buffer loans in `src/checker/loans.rs` across calls, branches and temporary return-stack moves. Prevent owner duplication, dangling references and conflicting writes.
- [ ] Implement safe access and checked size arithmetic in `src/runtime` and emitted Rust. Bound allocation before requesting memory. Keep host addresses out of kforth.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Converting a negative length or offset too early could turn a small error into a large allocation. Disable buffer creation and access together while leaving integer cells usable.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Allocate four bytes, write 42 at index 3 and read 42. Test the empty buffer and reject −1, index 4, impossible sizes and a byte outside 0 through 255.
- [ ] Check that a live read blocks an exclusive write and destruction. End the loan, retry the write and verify a neighboring byte is unchanged.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which of indices 3 and 4 is valid for a four-byte buffer?
2. Where should a negative length be rejected before allocation in `src/runtime`?
3. Why is copying an index legal when duplicating the buffer owner is not?
4. How could a loop retain a read loan accidentally and prevent the next iteration’s write?
