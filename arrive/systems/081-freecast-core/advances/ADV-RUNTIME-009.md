---
advance:
  id: "ADV-RUNTIME-009"
  title: "Step through checked words and inspect both stacks"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "tooling", "checker", "repl", "core"]
  started_at: "2026-12-19T13:11:00Z"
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

[Phase 20](../../../../docs/roadmap.md#phase-20) · [Design reference](../../../../docs/tech-direction/repl-contract.md#execution-and-rollback) · Follows [ADV-TOOLING-001](ADV-TOOLING-001.md)

Expose a bounded, read-only view of interpreter execution at source-level stops.

## Behavioral Change

Pause before a word, step into or over a call and inspect frames, data, return values, owners, loans and tentative storage without moving a value.

Trace `9 4 >r 2 + r> *`. Predict whether scanning all occupied slots can reconstruct the stack after `>r` and `+`. Compare stopping on a call, entering its body and aborting a write inside it.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Trace `src/runtime/mod.rs` and the checker's slot assignments. Preserve source stops for shuffles that emit no runtime operation, and map generated code to its origin.
- [ ] Implement pause, resume, step out and abort with bounded snapshots. Keep the same instruction budgets, rollback and final results as ordinary interpretation.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Inspection could extend a loan or consume a job. Copy only display data and fall back to normal evaluation if debugging changes program behavior.

## Evidence

- [ ] Trace `9 4 >r 2 + r> *` through both stacks to 44. Step through a nested word and a temporary string loan and compare with uninterrupted execution.
- [ ] Stop after a tentative write and abort. Confirm no published output or storage change and no budget reset across repeated pauses.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which stack contains 4 just after `2 +` and what is on the other stack?
2. Where can the checker preserve the location of a shuffle that the interpreter never executes as an instruction?
3. How could an inspector that clones every live value change a program's resource behavior?
4. What would you show at a task join while keeping a worker's private stack separate?
