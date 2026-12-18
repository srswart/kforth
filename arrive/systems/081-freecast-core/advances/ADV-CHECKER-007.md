---
advance:
  id: "ADV-CHECKER-007"
  title: "Check integer arithmetic and preserve both division results"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "runtime", "backend", "repl", "core", "hosts"]
  started_at: "2026-12-18T04:53:51.871724991+00:00"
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

Use signed 32-bit arithmetic, including two-result Forth division words, in straight-line definitions and at the prompt. See the [Phase 6B contract](../../../../docs/tech-direction/prototype-contract.md#phase-6b-integers-and-flags).

## Behavioral Change

Programs can use signed arithmetic, scaling and quotients without losing the lower stack. A zero divisor fails atomically in sessions.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-CHECKER-007.
- [ ] Pin order, sign, width and overflow in the contract.
- [ ] Check typed inputs and create fresh IDs in result order.
- [ ] Implement and exercise both execution paths.

## Bug Fixes

None recorded.

## Risk + Rollback

Dropping the remainder or using a narrow product silently changes calculations.

Revert the arithmetic entries and their lowering together. Existing + and * keep their earlier meaning.

## Evidence

- [ ] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [ ] Test all new operations, rejected operands, negative remainders, zero divisors and rollback.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- Which dividend reaches division?
- What does /mod return first?
- Why widen a product?
- What state survives a zero divisor?
