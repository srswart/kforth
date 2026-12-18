---
advance:
  id: "ADV-WEB-008"
  title: "Teach loops with a countdown and a saved accumulator"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "hosts", "repl", "runtime", "backend", "core"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T10:06:02.095262105Z
  review_time_estimate_minutes: 111
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 56
  risk_flags: []
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "No preparatory refactor needed for this change."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 6D](../../../../docs/roadmap.md#phase-6d) · [Loop design](../../../../docs/tech-direction/phase-6.md#6d--structured-loops-and-checked-return-stack-operations) · Depends on [ADV-RUNTIME-005](ADV-RUNTIME-005.md)

Demonstrate the difference between data-stack values, temporary return-stack values and loop control in the playground.

## Behavioral Change

A learner can run a finite sum, predict its stack, correct an unbalanced return-stack operation and recover after a budget error.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-WEB-008.
- [x] Add an example that saves an accumulator, restores it for addition and returns the final sum. Provide a trace for inputs 0 and 3 in `docs/learning/`.
- [x] Add structural highlighting, prompt continuation and concise error guidance in `web/`. Keep unfinished or failed input from changing the displayed committed stack.
- [x] Extend `tests/hosts.py` and `tests/browser.py` with a shared compiled example and negative submission cases. Add a repair prompt and separate probes.

## Bug Fixes

None recorded.

## Risk + Rollback

A final number can be correct even if a return-stack slot leaks across calls. Remove the starter if the lesson or displayed state disagrees with the checked semantics.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Sum integers from 1 through n for 0, 1 and 4 on all five paths. Require 0, 1 and 10, and preserve a caller prefix in both REPLs.
- [x] Omit one restore and check the diagnostic before execution. Run a bounded exhaustion case on desktop and offline touch, then run a valid command.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- At `088afde` the terminal test failed on the missing example and Chromium detected a clipped examples menu. The [starter](../../../../examples/loops.kf) and scrolling menu passed on desktop and offline touch emulation. The editor fits 320, 390 and 1280 px. No physical device was tested.
- Verified sums for 0, 1 and 4 on native, WASI, compiled browser Wasm and both REPLs. The sessions preserve the caller prefix, reject a missing restore and recover after budget exhaustion. Local runs passed 111 tests in each Rust profile, formatting, strict Clippy, 45 compiled host checks and 39 browser suite checks.
- [Lessons 17–20](../../../../docs/learning/phase-6d.md) include the zero and three trip traces. All eight new prompts were checked against solutions and mistaken versions. The [counter experiment](../../../evidence/ADV-WEB-008.json) records the first starter call to distinguish two implementations.

## Check for Understanding

1. For `77 3 sum-to`, what is on each stack at the second `WHILE` and immediately after the final `R>`?
2. How does the browser discover the spelling and help text of `R@`, and what should `tests/browser.py` see for a mixed-case loop?
3. Which of the three starter calls exposes a version that increments the saved value by one on each trip, and why do the earlier calls pass?
4. Why does deleting the last `R>` in `examples/loops.kf` fail even when the input is zero? What should happen to an existing definition of `sum-to`?
5. How could you extend the browser budget test to detect an image edit leaking from an interrupted loop, even if the stack height never changes?
