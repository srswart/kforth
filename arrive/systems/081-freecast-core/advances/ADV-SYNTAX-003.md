---
advance:
  id: "ADV-SYNTAX-003"
  title: "Parse nested conditionals and continue incomplete input"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "repl", "checker", "core", "hosts"]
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

[Phase 6C](../../../../docs/roadmap.md#phase-6c) · [Conditional design](../../../../docs/tech-direction/phase-6.md#6c--conditional-execution-with-ownership-checking) · Depends on [ADV-CORE-005](ADV-CORE-005.md)

Introduce a structured representation for `IF … ELSE … THEN` with an optional false arm. Preserve source positions and keep the scanner responsible for comments and quoted text.

## Behavioral Change

The parser groups nested arms in files and expressions. An unfinished conditional requests another prompt line. An unmatched closer produces an immediate diagnostic.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-SYNTAX-003.
- [ ] Specify keyword reservation, case folding and migration for existing names in `docs/tech-direction/prototype-contract.md`.
- [ ] Extend `src/syntax` with nested blocks, exact delimiter spans and a bounded nesting policy. Keep signature parsing separate.
- [ ] Teach `src/repl` when to wait, cancel or fail. Until lowering exists, report an unsupported construct instead of silently executing a partial block.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

An unmatched marker could absorb a later definition or turn a prompt into an endless continuation. Revert block recognition and continuation together, retaining ordinary token behavior.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Parse a nested conditional with a quoted `"THEN"` and a comment containing `ELSE`. Check which opening token each closer belongs to.
- [ ] Exercise mixed case, duplicate `ELSE`, stray `THEN`, missing closer at file end, continuation and reset in `tests/terminal.rs`.
- [ ] Compare an existing definition named `IF` with the new keyword rule and document the diagnostic or compatibility path.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Where should `src/syntax` attach the first `ELSE` in `IF IF 1 ELSE 2 THEN ELSE 3 THEN`?
2. Why must `"THEN"` stay on the data stack when it occurs in a selected arm?
3. Which incomplete inputs should `src/repl` retain, and which should fail immediately?
4. What happens to a previously legal word called `if` when case-insensitive control markers are introduced?
