---
advance:
  id: "ADV-REPL-005"
  title: "Preserve named state and reclaim managed storage on every exit"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "runtime", "backend", "checker", "web", "hosts", "core"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T11:36:54.296395701Z
  review_time_estimate_minutes: 59
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 30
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

[Phase 7](../../../../docs/roadmap.md#phase-7) · [Ownership model](../../../../docs/solution-intent.md#how-the-stack-enforces-ownership) · Depends on [ADV-RUNTIME-006](ADV-RUNTIME-006.md)

Define the lifetime and resource budget of named state, including the distinction between a running instance, a console submission and a replacement program.

## Behavioral Change

A successful submission publishes its writes once. A failed one leaves prior storage readable. Independent sessions and compiled instances start with their own initialized state.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-REPL-005.
- [x] Specify what persists across calls, `clear`, `reset`, editor Run and instance disposal. Ensure retained definitions do not replay initialization each time `src/repl` checks input.
- [x] Account for retained bytes across named storage and stack roots. Specify how moves, snapshots, replacements and temporaries affect budgets and release.
- [x] Integrate tentative cell and buffer mutations with existing session commit, output and rollback. Test cleanup after errors, early exits and successful replacement.

## Bug Fixes

None recorded.

## Risk + Rollback

A tentative write through a shared snapshot could corrupt committed state even when the stack display is unchanged. Disable retention of the new types across submissions until rollback and cleanup are reliable.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Write a cell and change a buffer byte, then force a bounds error in the same submission. Probe both previous values and the next valid write. Compare fresh instances.
- [x] Measure repeated create, move, release and reset cycles at the configured limits. Moving an owner off the data stack must not evade accounting or double the charge.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Red tests in af77e2b preceded 1339e8f. Review the tests, shared storage implementation and evidence separately. Each backend must agree on when to publish the state.
- 131 tests passed, including 16 full-budget move and reset cycles and a weak-reference check for replacement. Native and WASI returned 404. Compiled Wasm preserved 404 after a bad write and a retention failure, recovered to 505 and kept another instance at 300.
- See the [lifetime table](../../../../docs/tech-direction/storage.md#named-buffers-and-session-lifetime) and [CFUNotes](../../../evidence/ADV-REPL-005.json).

## Check for Understanding

1. Why must a dictionary recheck after `data take-buffer` leave the slot vacant? Compare `clear`, `reset` and Run.
2. Why can you duplicate `data` but not `data take-buffer`? Repair `data take-buffer & >R data !` and explain why `take-buffer` has that spelling.
3. Two named buffers use 1 MiB each. After moving one to the stack, will a new one-byte owner fit? Which roots count, and why does the image limit alone fail to cover them?
4. In the retained fixture, follow `0 update`, then `4 update` in separate calls. Which writes roll back and what does `observe` return?
5. How could you prove an old allocation is released when a buffer is replaced, even if Wasm memory never shrinks?
