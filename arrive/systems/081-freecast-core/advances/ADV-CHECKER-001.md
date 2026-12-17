---
advance:
  id: "ADV-CHECKER-001"
  title: "Check arithmetic stack effects and lower calls to typed IR"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "core", "hosts"]
  started_at: "2026-12-17T10:21:23Z"
  implementation_completed_at: 2026-12-17T10:38:38.916483056Z
  review_time_estimate_minutes: 20
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
  evidence: [tdd:red-green, tests:e2e, tests:unit]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: New module with no existing logic to refactor.
    tdd:
      status: applied
  status: complete
---

## Objective

Reject incorrect word composition before any target-specific build starts.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules).

## Behavioral Change

The implementation has the following behavior.

- The check command accepts math.kf without running Cargo and rejects unknown calls, stack errors and incompatible signatures.
- Checked instructions carry operand IDs, result IDs and spans. A call preserves the caller’s stack below its inputs.
- String operations remain explicitly unavailable until the ownership advances.

## Planned Implementation Tasks

- [x] Create or confirm the feature branch for ADV-CHECKER-001.
- [x] Keep diagnostic rendering separate from the checker.
- [x] Write tests for square, calculate, a preserved stack prefix, bad exports, duplicate names, underflow, extra outputs and calls to later words.
- [x] In src/checker/ resolve signatures in definition order and simulate literals, dup, swap, drop, +, * and user calls.
- [x] Expose only checked modules to later stages and connect check in src/driver/ and src/lib.rs.

## Bug Fixes

No defects recorded.

## Risk + Rollback

Accidentally reading below the declared inputs could make a broken word appear valid in one caller.

Disable semantic success in the driver and retain parser diagnostics until the checker is corrected.

## Evidence

- [x] Record preparatory tidying separately or explain why none was needed.
- [x] Capture the failing test and its passing rerun with the implementation.
- [x] Run checker tests and assert that check returns nonzero for each invalid fixture with no Cargo invocation.

## CI Evidence Notes

Local tests only. The checkout has no ARRIVE ruleset bundle or lock for PR rule evaluation and attestation.

## Changes Made

### 2026-12-17

- Added the new checker on `work` with no prior stack logic to refactor. In e0f5971 the math and underflow CLI tests both failed because semantic checking was unavailable.
- Implemented `kforth::check` in `src/lib.rs`, definition-local stacks and checked instructions in `src/checker/mod.rs`, and the success path in `src/driver/mod.rs`. Updated the usage examples in `docs/development.md`.
- All 17 tests passed in both profiles. With an empty search path, the release executable accepted the three words in `examples/math.kf` and rejected all three files in `tests/fixtures/` with status 1. Formatting and Clippy also passed.

## Check for Understanding

- How does `src/checker/mod.rs` distinguish an unknown word from a call to a later definition?
- In `src/checker/tests.rs`, which value IDs survive the swap and the subsequent calls to identity and discard?
