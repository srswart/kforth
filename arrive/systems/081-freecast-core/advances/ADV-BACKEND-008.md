---
advance:
  id: "ADV-BACKEND-008"
  title: "Preserve both stacks across loops and nested calls"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "runtime", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 55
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-6d-loops) · Follows [ADV-BACKEND-007](ADV-BACKEND-007.md)

Translate both structured loop forms and compute logical `depth` across word boundaries.

## Behavioral Change

Loop counters, accumulators and the caller's untouched stack prefix survive each iteration and call.

## Planned Implementation Tasks

- [ ] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Trace `examples/loops.kf` and a `BEGIN … UNTIL` case with two values exchanged at a back edge. Add a nested helper that reports depth.
- [ ] Lower loop headers, exits and simultaneous local transfers in `src/backend/direct.rs`. Pass prefix depth privately while preserving public signatures.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A sequential assignment can overwrite a live operand. Disable direct loop emission if a back edge changes either stack.

## Evidence

- [ ] Compare `sum-to` on −1, 0 and 4 for 0, 0 and 10. Check a one-iteration `UNTIL` and an inner call with an extra data item below its input.
- [ ] Keep checker rejection of a leaking return-stack item. Verify `depth` excludes saved return values.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What do the two stacks hold immediately after the first `1-` in `4 sum-to`?
2. Which values must the emitter carry from `REPEAT` back to `BEGIN` in `examples/loops.kf`?
3. What happens if the first of two local writes destroys the second source during a swap?
4. How would an outer caller's unused integer change an inner `depth` result without changing its export signature?
