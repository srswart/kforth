---
advance:
  id: "ADV-CHECKER-006"
  title: "Check and execute ownership-aware Forth stack words"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "runtime", "backend", "repl", "hosts", "core"]
  started_at: "2026-12-18T04:16:09.351168769+00:00"
  implementation_completed_at: 2026-12-18T04:24:27.429881690Z
  review_time_estimate_minutes: 55
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 28
  risk_flags: []
  evidence: [tidy:preparatory, tdd:red-green, tests:unit, tests:integration]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: applied
    tdd:
      status: applied
  status: complete
---

## Objective

Provide ten standard or widely used stack operations with the same ownership guarantees as dup and drop. See the [Phase 6A contract](../../../../docs/tech-direction/prototype-contract.md).

## Behavioral Change

Programs can reorder opaque resources, copy eligible values, end loans and observe data stack depth in interpreted and compiled words.

## Planned Implementation Tasks

- [x] Confirm the feature branch for ADV-CHECKER-006.
- [x] Lower stack operations using value IDs and apply copy and loan checks to affected operands.
- [x] Thread the caller stack height through calls without exposing values or changing the scalar host ABI.
- [x] Exercise failures and successful variants and record the stack contract.

## Bug Fixes

None recorded.

## Risk + Rollback

A reordered ID can accidentally alias an owner. Frame-local depth can hide a caller prefix.

Revert new dictionary entries and lowering together with the depth plumbing.

## Evidence

- [x] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [x] Verify every stack effect, underflows, resource combinations and nested depth.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- After extracting the copy diagnostic, five new checker, backend and REPL tests failed on the missing vocabulary. The completed workspace passed 72 tests and Clippy. An invariant test checks the dictionary labels against the actual permutations.
- The checker preserves retained IDs, allocates only copied results and sequences loan releases. The runtime and backend consume the same rules. A hidden height argument propagates through depth-dependent calls without changing host exports.
- Updated docs/tech-direction/prototype-contract.md and recorded two experiments in arrive/evidence/ADV-CHECKER-006.json.

## Check for Understanding

- Which operand of `tuck` is copied, and what would go wrong if loan checks treated both inputs as moves?
- Which IDs are new after `2over` and which are reused after `2swap`?
- Why do `sample & 2drop` and `sample & swap 2drop` have different outcomes?
- How can two calls with identical arguments see different data stack heights? Which generated parameter accounts for the difference?
- What happens to a 1023-value session when a submission ends with `2dup`?
