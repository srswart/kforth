---
advance:
  id: "ADV-BACKEND-010"
  title: "Publish bounded UTF-8 output from direct exports"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 90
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-6e-output) · Follows [ADV-BACKEND-009](ADV-BACKEND-009.md)

Implement the compiled browser output interface for nested words, silent calls and failures.

## Behavioral Change

A host reads one completed call's text through the existing getters and still receives its signed integer or void result.

## Planned Implementation Tasks

- [ ] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Pin the exact bytes of `examples/format.kf` and add success, trap and silent calls on a single instance in `tests/hosts.py`.
- [ ] Reserve a bounded output area. Encode scalars, spaces, newlines and signed integers. Publish pointer and length only after success and clear them on entry.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A stale pointer can expose partial text after a trap. Reject output operations until publication is atomic if the recovery case fails.

## Evidence

- [ ] Check that `report()` returns 7 and writes exactly `"A   B\nAB\n7 \n"`. Verify the 8 KiB boundary and a multibyte scalar.
- [ ] Run `fail(0)` from `tests/fixtures/output-trap.kf` and check both getters are zero. Retry successfully and verify silent modules omit the getters.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What does `7 dup . cr` leave on the stack and which bytes does it publish?
2. Which calls in `examples/format.kf` share a buffer and when should the host read it?
3. How could a trap after `65 emit` leak an earlier successful result?
4. What test distinguishes 8,192 bytes from 8,192 Unicode scalars?
