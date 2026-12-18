---
advance:
  id: "ADV-CHECKER-006"
  title: "Check and execute ownership-aware Forth stack words"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "runtime", "backend", "repl", "hosts", "core"]
  started_at: "2026-12-18T04:16:09.351168769+00:00"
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

Provide ten standard or widely used stack operations with the same ownership guarantees as dup and drop. See the [Phase 6A contract](../../../../docs/tech-direction/prototype-contract.md).

## Behavioral Change

Programs can reorder opaque resources, copy eligible values, end loans and observe data stack depth in interpreted and compiled words.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-CHECKER-006.
- [ ] Lower stack operations using value IDs and apply copy and loan checks to affected operands.
- [ ] Thread the caller stack height through calls without exposing values or changing the scalar host ABI.
- [ ] Exercise failures and successful variants and record the stack contract.

## Bug Fixes

None recorded.

## Risk + Rollback

A reordered ID can accidentally alias an owner. Frame-local depth can hide a caller prefix.

Revert new dictionary entries and lowering together with the depth plumbing.

## Evidence

- [ ] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [ ] Verify every stack effect, underflows, resource combinations and nested depth.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- What can over copy?
- Which ID survives nip?
- How does 2drop release loans?
- Can two calls to the same word see different depths?
