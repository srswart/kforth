---
advance:
  id: "ADV-SYNTAX-003"
  title: "Parse nested conditionals and continue incomplete input"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "repl", "checker", "core", "hosts"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T07:34:04.864380175Z
  review_time_estimate_minutes: 35
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 15
  risk_flags: [public_api]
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

[Phase 6C](../../../../docs/roadmap.md#phase-6c) · [Conditional design](../../../../docs/tech-direction/phase-6.md#6c--conditional-execution-with-ownership-checking) · Depends on [ADV-CORE-005](ADV-CORE-005.md)

Introduce a structured representation for `IF … ELSE … THEN` with an optional false arm. Preserve source positions and keep the scanner responsible for comments and quoted text.

## Behavioral Change

The parser groups nested arms in files and expressions. An unfinished conditional requests another prompt line. An unmatched closer produces an immediate diagnostic.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-SYNTAX-003.
- [x] Specify keyword reservation, case folding and migration for existing names in `docs/tech-direction/prototype-contract.md`.
- [x] Extend `src/syntax` with nested blocks, exact delimiter spans and a bounded nesting policy. Keep signature parsing separate.
- [x] Teach `src/repl` when to wait, cancel or fail. Until lowering exists, report an unsupported construct instead of silently executing a partial block.

## Bug Fixes

None recorded.

## Risk + Rollback

An unmatched marker could absorb a later definition or turn a prompt into an endless continuation. Revert block recognition and continuation together, retaining ordinary token behavior.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Parse a nested conditional with a quoted `"THEN"` and a comment containing `ELSE`. Check which opening token each closer belongs to.
- [x] Exercise mixed case, duplicate `ELSE`, stray `THEN`, missing closer at file end, continuation and reset in `tests/terminal.rs`.
- [x] Compare an existing definition named `IF` with the new keyword rule and document the diagnostic or compatibility path.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- The parser and terminal tests failed first at `2aa8221`. The full `cargo test --locked` suite then passed, including the 32/33 nesting boundary and exact UTF-8 spans.
- `see IF` returned help. A definition named IF failed at the name. A complete conditional was held at the checker until ADV-CHECKER-008.
- The [migration experiment](../../../evidence/ADV-SYNTAX-003.json) records how the previous terminal treated all three names.

## Check for Understanding

1. In `1 IF 0 IF "THEN" ELSE 2 THEN ELSE 3 THEN`, which tokens end each arm and which one is data?
2. Why does `Parser::instruction` call `next` instead of searching for the next occurrence of THEN in the original string?
3. Why does `Session::feed` retain `1 IF` but immediately reject `: x ( -- ) IF ;`?
4. What could a v0.4.1 program named `If` do that now fails, and how would you migrate the definition and each call?
5. How does the syntax layer let `see ELSE` inspect a marker without treating it as an unmatched delimiter?
