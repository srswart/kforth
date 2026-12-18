---
advance:
  id: "ADV-WEB-008"
  title: "Teach loops with a countdown and a saved accumulator"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "hosts", "repl", "runtime", "backend", "core"]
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

[Phase 6D](../../../../docs/roadmap.md#phase-6d) · [Loop design](../../../../docs/tech-direction/phase-6.md#6d--structured-loops-and-checked-return-stack-operations) · Depends on [ADV-RUNTIME-005](ADV-RUNTIME-005.md)

Demonstrate the difference between data-stack values, temporary return-stack values and loop control in the playground.

## Behavioral Change

A learner can run a finite sum, predict its stack, correct an unbalanced return-stack operation and recover after a budget error.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-WEB-008.
- [ ] Add an example that saves an accumulator, restores it for addition and returns the final sum. Provide a trace for inputs 0 and 3 in `docs/learning/`.
- [ ] Add structural highlighting, prompt continuation and concise error guidance in `web/`. Keep unfinished or failed input from changing the displayed committed stack.
- [ ] Extend `tests/hosts.py` and `tests/browser.py` with a shared compiled example and negative submission cases. Add a repair prompt and separate probes.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A final number can be correct even if a return-stack slot leaks across calls. Remove the starter if the lesson or displayed state disagrees with the checked semantics.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Sum integers from 1 through n for 0, 1 and 4 on all five paths. Require 0, 1 and 10, and preserve a caller prefix in both REPLs.
- [ ] Omit one restore and check the diagnostic before execution. Run a bounded exhaustion case on desktop and offline touch, then run a valid command.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Where is the accumulator when the countdown condition is false on entry?
2. For n equal to 4, which partial sum should a trace show after two descending iterations?
3. Why would testing only n equal to 1 miss a loop that never repeats?
4. What should `tests/browser.py` check after an exhausted loop besides the text of the error?
