---
advance:
  id: "ADV-RUNTIME-006"
  title: "Add owned buffers with checked indexed reads and writes"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "syntax", "backend", "core", "hosts"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T11:33:22.812019360Z
  review_time_estimate_minutes: 68
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 35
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

[Phase 7](../../../../docs/roadmap.md#phase-7) · [Ownership model](../../../../docs/solution-intent.md#how-the-stack-enforces-ownership) · Depends on [ADV-CHECKER-010](ADV-CHECKER-010.md)

Provide managed byte storage using the established owner and loan model. Make length, initialization, index and byte ranges explicit.

## Behavioral Change

An owner may lend a buffer for reading or exclusive mutation. Invalid sizes, indices and byte values fail predictably. Releasing an owner frees its storage once.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-RUNTIME-006.
- [x] Define the buffer type, allocation, length, access and release effects. Specify any explicit clone behavior, byte initialization and failure conditions.
- [x] Track buffer loans in `src/checker/loans.rs` across calls, branches and temporary return-stack moves. Prevent owner duplication, dangling references and conflicting writes.
- [x] Implement safe access and checked size arithmetic in `src/runtime` and emitted Rust. Bound allocation before requesting memory. Keep host addresses out of kforth.

## Bug Fixes

None recorded.

## Risk + Rollback

Converting a negative length or offset too early could turn a small error into a large allocation. Disable buffer creation and access together while leaving integer cells usable.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Allocate four bytes, write 42 at index 3 and read 42. Test the empty buffer and reject −1, index 4, impossible sizes and a byte outside 0 through 255.
- [x] Check that a live read blocks an exclusive write and destruction. End the loan, retry the write and verify a neighboring byte is unchanged.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Red tests in d39fda5 precede the shared buffer runtime, checker and backend commit. Keep these changes together across the typed instruction vocabulary. Review the tests and this learning record separately.
- All 128 tests and strict Clippy passed. Native and WASI returned 42. In compiled Wasm, negative and excessive byte values, lengths and indices trapped. Valid reads still returned 42 at index 3 and zero at index 2.
- See the [effects and limits](../../../../docs/tech-direction/storage.md#owned-buffers) and [CFUNotes](../../../evidence/ADV-RUNTIME-006.json).

## Check for Understanding

1. Trace `4 buffer &mut 3 42 b! & 2 b@`. Which owner remains and why is the byte zero?
2. Which checker state prevents `4 buffer & >R drop`? How would you end the loan and retry?
3. What happens to the original when a word writes to a clone? Demonstrate it with two byte reads.
4. Why propagate a failed `b@` out of a generated word before raising a Wasm trap? How could repeated calls reveal a mistake?
5. How many maximum-length clones can follow one maximum-length allocation before the work limit rejects another? Would dropping each clone change that?
