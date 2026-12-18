---
advance:
  id: "ADV-CHECKER-007"
  title: "Check integer arithmetic and preserve both division results"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "runtime", "backend", "repl", "core", "hosts"]
  started_at: "2026-12-18T04:53:51.871724991+00:00"
  implementation_completed_at: 2026-12-18T05:00:29.236952596Z
  review_time_estimate_minutes: 59
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 30
  risk_flags: []
  evidence: [tidy:preparatory, tdd:red-green, tests:unit, tests:integration, tests:e2e]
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

Use signed 32-bit arithmetic, including two-result Forth division words, in straight-line definitions and at the prompt. See the [Phase 6B contract](../../../../docs/tech-direction/prototype-contract.md#phase-6b-integers-and-flags).

## Behavioral Change

Programs can use signed arithmetic, scaling and quotients without losing the lower stack. A zero divisor fails atomically in sessions.

## Planned Implementation Tasks

- [x] Confirm the feature branch for ADV-CHECKER-007.
- [x] Pin order, sign, width and overflow in the contract.
- [x] Check typed inputs and create fresh IDs in result order.
- [x] Implement and exercise both execution paths.

## Bug Fixes

None recorded.

## Risk + Rollback

Dropping the remainder or using a narrow product silently changes calculations.

Revert the arithmetic entries and their lowering together. Existing + and * keep their earlier meaning.

## Evidence

- [x] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [x] Test all new operations, rejected operands, negative remainders, zero divisors and rollback.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Tidy extracted a checked integer accessor in src/runtime/mod.rs. The original 72 tests passed.
- Test introduced four failures for missing arithmetic, result slots and terminal recovery. The completed workspace passed 76 tests and strict Clippy.
- Implemented 16 integer words. Both execution paths use src/runtime/division.rs. The native scaled probe matched the console. Saved two experiments in arrive/evidence/ADV-CHECKER-007.json.

## Check for Understanding

- For `50000 50000 1001 */mod`, at what point must src/runtime/division.rs widen the operands? Why might `* /mod` even change the sign?
- Trace the tuple bindings in src/backend/mod.rs for `-17 5 /mod -`. What wrong result could pass a test that ended with addition?
- How does src/checker/mod.rs distinguish two intermediate outputs from the single return value a user word may declare?
- Why do `-7 2/` and `-7 2 /` differ? Which Rust operations account for it?
- In tests/repl.rs, what must survive if `0 /` follows a valid image edit in one submission? How would you verify the pixels?
