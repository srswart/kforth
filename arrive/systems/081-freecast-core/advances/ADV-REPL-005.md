---
advance:
  id: "ADV-REPL-005"
  title: "Preserve named state and reclaim managed storage on every exit"
  system: "081-freecast-core"
  primary_component: "repl"
  components: ["repl", "runtime", "backend", "checker", "web", "hosts", "core"]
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
  status: planned
---

## Objective

[Phase 7](../../../../docs/roadmap.md#phase-7) · [Ownership model](../../../../docs/solution-intent.md#how-the-stack-enforces-ownership) · Depends on [ADV-RUNTIME-006](ADV-RUNTIME-006.md)

Define the lifetime and resource budget of named state, including the distinction between a running instance, a console submission and a replacement program.

## Behavioral Change

A successful submission publishes its writes once. A failed one leaves prior storage readable. Independent sessions and compiled instances start with their own initialized state.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-REPL-005.
- [ ] Specify what persists across calls, `clear`, `reset`, editor Run and instance disposal. Ensure retained definitions do not replay initialization each time `src/repl` checks input.
- [ ] Account for retained bytes across named storage and stack roots. Specify how moves, snapshots, replacements and temporaries affect budgets and release.
- [ ] Integrate tentative cell and buffer mutations with existing session commit, output and rollback. Test cleanup after errors, early exits and successful replacement.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A tentative write through a shared snapshot could corrupt committed state even when the stack display is unchanged. Disable retention of the new types across submissions until rollback and cleanup are reliable.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Write a cell and change a buffer byte, then force a bounds error in the same submission. Probe both previous values and the next valid write. Compare fresh instances.
- [ ] Measure repeated create, move, release and reset cycles at the configured limits. Moving an owner off the data stack must not evade accounting or double the charge.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. When `src/repl` rechecks the dictionary, why must a saved initializer not run again?
2. Which two reads would distinguish complete rollback from merely restoring the displayed stack?
3. How could measuring only values on the data stack underestimate memory after a move to named storage?
4. How would you test release after a failed editor Run without relying on a shrinking Wasm heap?
