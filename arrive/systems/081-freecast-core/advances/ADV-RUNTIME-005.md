---
advance:
  id: "ADV-RUNTIME-005"
  title: "Execute loops with bounded interactive work and consistent Rust lowering"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "backend", "checker", "repl", "core", "hosts"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T09:57:32.328409346Z
  review_time_estimate_minutes: 53
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 26
  risk_flags: []
  evidence: [tidy:preparatory, tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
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

[Phase 6D](../../../../docs/roadmap.md#phase-6d) · [Loop design](../../../../docs/tech-direction/phase-6.md#6d--structured-loops-and-checked-return-stack-operations) · Depends on [ADV-SYNTAX-004](ADV-SYNTAX-004.md)

Run the checked loop structure without turning iterations into recursive calls. Carry only live values into the next iteration.

## Behavioral Change

Both execution paths agree on test order and stack results. Excessive interactive work fails with a diagnostic and leaves the last committed session usable.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-RUNTIME-005.
- [x] Reuse iteration storage in `src/runtime/mod.rs`. Charge repeated tests and jumps against the existing submission budget, including loops with an empty body.
- [x] Emit structured Rust loops in `src/backend/mod.rs`. Preserve move and drop order, caller height and temporary return-stack values. Document any difference between compiled and interactive limits.
- [x] Exercise an in-loop branch, a nested loop and an owned resource whose mutation must roll back if the submission fails.

## Bug Fixes

None recorded.

## Risk + Rollback

A jump that bypasses work accounting can hang the browser tab. Turn off loop execution and code generation while retaining rejection tests and session limits.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Compare zero, one and many iterations. Confirm that a finite loop longer than the call-depth limit succeeds within the instruction budget and does not grow storage per iteration.
- [x] Use a bounded test harness for a nonterminating interactive loop. Verify an earlier image edit, stack and dictionary roll back. Keep compiled execution probes finite.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Extracted control flow result helpers in `b83d119`. Six tests failed at `be22744`. The zero-trip test initially counted only executed values and missed a skipped slot. It now compares frame lengths across trip counts. All 110 workspace tests and strict Clippy passed.
- Native and WASI printed 536. All 17 browser calls matched the [fixture](../../../../tests/fixtures/loops.kf). The full host suite passed 42 cases. A subprocess with a five-second timeout verified exhaustion and continued use after both infinite interactive forms. Compiled probes were finite.
- A 10,000-trip loop used the same frame length and capacity as one trip. The image test checked one snapshot copy and three writes. The [experiments](../../../evidence/ADV-RUNTIME-005.json) show the instruction limit and a Rust error from an incorrect swap.

## Check for Understanding

1. Why does `BEGIN 2 UNTIL` exit on the first trip while `BEGIN 2 WHILE REPEAT` keeps going?
2. Which instructions account for the five steps beyond the completed trips in `19999 BEGIN dup 0> WHILE 1- REPEAT`?
3. How does `Machine::run` avoid both overwriting a swap source and retaining a fresh set of locals after every trip?
4. How does the image work budget test distinguish one snapshot copy from a new copy on every inversion?
5. Why does the sequential image swap in the Rust experiment report E0382 at the break rather than at the first assignment?
