---
advance:
  id: "ADV-CHECKER-001"
  title: "Check arithmetic stack effects and lower calls to typed IR"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "core"]
  started_at: "2026-12-17T10:21:23Z"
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

Reject incorrect word composition before any target-specific build starts.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules).

## Behavioral Change

After this advance:

- The check command accepts math.kf without running Cargo and rejects unknown calls, stack errors and incompatible signatures.
- Checked instructions carry operand IDs, result IDs and spans. A call preserves the caller’s stack below its inputs.
- String operations remain explicitly unavailable until the ownership advances.

## Planned Implementation Tasks

- [ ] Create or confirm the feature branch for ADV-CHECKER-001.
- [ ] Keep diagnostic rendering separate from the checker.
- [ ] Write tests for square, calculate, a preserved stack prefix, bad exports, duplicate names, underflow, extra outputs and calls to later words.
- [ ] In src/checker/ resolve signatures in definition order and simulate literals, dup, swap, drop, +, * and user calls.
- [ ] Expose only checked modules to later stages and connect check in src/driver/ and src/lib.rs.

## Bug Fixes

No defects recorded.

## Risk + Rollback

Accidentally reading below the declared inputs could make a broken word appear valid in one caller.

Disable semantic success in the driver and retain parser diagnostics until the checker is corrected.

## Evidence

- [ ] Record preparatory tidying separately or explain why none was needed.
- [ ] Capture the failing test and its passing rerun with the implementation.
- [ ] Run checker tests and assert that check returns nonzero for each invalid fixture with no Cargo invocation.

## CI Evidence Notes

Attach the CI run or record external results with `arrive evidence record` after `arrive pr check --strict`.

## Changes Made

Implementation pending.

## Check for Understanding

- How does src/checker/ keep a callee from using the caller’s extra stack entries?
- Which IDs are read and written for dup followed by multiplication?
