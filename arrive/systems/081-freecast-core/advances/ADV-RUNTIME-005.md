---
advance:
  id: "ADV-RUNTIME-005"
  title: "Execute loops with bounded interactive work and consistent Rust lowering"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "backend", "checker", "repl", "core", "hosts"]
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
  status: in_progress
---

## Objective

[Phase 6D](../../../../docs/roadmap.md#phase-6d) · [Loop design](../../../../docs/tech-direction/phase-6.md#6d--structured-loops-and-checked-return-stack-operations) · Depends on [ADV-SYNTAX-004](ADV-SYNTAX-004.md)

Run the checked loop structure without turning iterations into recursive calls. Carry only live values into the next iteration.

## Behavioral Change

Both execution paths agree on test order and stack results. Excessive interactive work fails with a diagnostic and leaves the last committed session usable.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-RUNTIME-005.
- [ ] Reuse iteration storage in `src/runtime/mod.rs`. Charge repeated tests and jumps against the existing submission budget, including loops with an empty body.
- [ ] Emit structured Rust loops in `src/backend/mod.rs`. Preserve move and drop order, caller height and temporary return-stack values. Document any difference between compiled and interactive limits.
- [ ] Exercise an in-loop branch, a nested loop and an owned resource whose mutation must roll back if the submission fails.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A jump that bypasses work accounting can hang the browser tab. Turn off loop execution and code generation while retaining rejection tests and session limits.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Compare zero, one and many iterations. Confirm that a finite loop longer than the call-depth limit succeeds within the instruction budget and does not grow storage per iteration.
- [ ] Use a bounded test harness for a nonterminating interactive loop. Verify an earlier image edit, stack and dictionary roll back. Keep compiled execution probes finite.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Where is a pre-test loop’s flag consumed in the two execution paths?
2. Why must `src/runtime/mod.rs` charge work even if the loop body is empty?
3. What observation distinguishes reusing frame slots from allocating one per iteration?
4. How can a resource be edited on each iteration without being cloned for every trip?
