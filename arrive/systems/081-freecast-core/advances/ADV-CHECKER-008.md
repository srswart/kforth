---
advance:
  id: "ADV-CHECKER-008"
  title: "Check both arms and reconcile stack values and loans"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "backend", "runtime", "core", "hosts"]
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

[Phase 6C](../../../../docs/roadmap.md#phase-6c) · [Conditional design](../../../../docs/tech-direction/phase-6.md#6c--conditional-execution-with-ownership-checking) · Depends on [ADV-SYNTAX-003](ADV-SYNTAX-003.md)

Define the stack and ownership conditions under which execution can safely continue at `THEN`.

## Behavioral Change

The checker consumes one integer flag, checks both paths from the same remaining stack and reports incompatible exits before any arm runs. A missing false arm preserves its input.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CHECKER-008.
- [ ] Specify zero and nonzero flag semantics and the merge rule for stack height, types, owner identity and live loans in the language contract.
- [ ] In `src/checker/mod.rs` and `src/checker/loans.rs`, isolate each arm’s state. Keep unchanged IDs and describe how to select the appropriate result ID for differing values.
- [ ] Record both blocks and their exit mappings in the checked instructions. Reject unsupported reference merges with diagnostics at the join and relevant origin. Keep unfinished execution paths explicitly unavailable.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Matching only types could associate a loan with the wrong owner after a shuffle. Disable conditional lowering until every downstream consumer understands the exit mappings.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Accept `9 1 IF 2 ELSE 3 THEN +` with a single integer result. Reject an image as the flag and reject branches of unequal height or type.
- [ ] Check that `sample 0 IF dup drop THEN` fails even with a false flag. Compare a balanced read with a loan left live in only one arm.
- [ ] Inspect both paths in checker tests, including same-typed owners reordered in one arm and a branch that changes which owner a reference names.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. After consuming the flag in `9 1 IF 2 ELSE 3 THEN +`, what does each arm start with?
2. Which values can `src/checker/mod.rs` reuse after a join and which require selection by path?
3. How can two stacks with identical types have different loan relationships in `src/checker/loans.rs`?
4. Why must an illegal copy in an unselected arm still fail checking?
