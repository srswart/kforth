---
advance:
  id: "ADV-CHECKER-008"
  title: "Check both arms and reconcile stack values and loans"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "backend", "runtime", "core", "hosts"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T07:36:45.311949209Z
  review_time_estimate_minutes: 50
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 25
  risk_flags: [public_api]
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

[Phase 6C](../../../../docs/roadmap.md#phase-6c) · [Conditional design](../../../../docs/tech-direction/phase-6.md#6c--conditional-execution-with-ownership-checking) · Depends on [ADV-SYNTAX-003](ADV-SYNTAX-003.md)

Define the stack and ownership conditions under which execution can safely continue at `THEN`.

## Behavioral Change

The checker consumes one integer flag, checks both paths from the same remaining stack and reports incompatible exits before any arm runs. A missing false arm preserves its input.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CHECKER-008.
- [x] Specify zero and nonzero flag semantics and the merge rule for stack height, types, owner identity and live loans in the language contract.
- [x] In `src/checker/mod.rs` and `src/checker/loans.rs`, isolate each arm’s state. Keep unchanged IDs and describe how to select the appropriate result ID for differing values.
- [x] Record both blocks and their exit mappings in the checked instructions. Reject unsupported reference merges with diagnostics at the join and relevant origin. Keep unfinished execution paths explicitly unavailable.

## Bug Fixes

None recorded.

## Risk + Rollback

Matching only types could associate a loan with the wrong owner after a shuffle. Disable conditional lowering until every downstream consumer understands the exit mappings.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Accept `9 1 IF 2 ELSE 3 THEN +` with a single integer result. Reject an image as the flag and reject branches of unequal height or type.
- [x] Check that `sample 0 IF dup drop THEN` fails even with a false flag. Compare a balanced read with a loan left live in only one arm.
- [x] Inspect both paths in checker tests, including same-typed owners reordered in one arm and a branch that changes which owner a reference names.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Extracted block checking in `f96a0c8` and ran the unchanged suite. Three checker tests and one terminal test failed at `2d4df24`. All passed after lowering both arms. Strict Clippy passed.
- The flat instruction stream has one shared ID allocator. The two exits name the sources of each changed stack position. The terminal accepted a swap of unborrowed images and rejected mismatched surviving loans.
- See the [loan pairing decision](../../../evidence/ADV-CHECKER-008.json) and [merge contract](../../../../docs/tech-direction/prototype-contract.md#phase-6c-conditionals).

## Check for Understanding

1. For `9 1 IF 2 ELSE 3 THEN +`, what do the two exit instructions copy or move into ID 4, and why is ID 0 unchanged?
2. What would break in `Body::conditional` if checking the false path restarted the ID counter at the first free ID of the true path?
3. Why does `IF & ELSE & THEN width` fail on a single image, while `& swap` followed by a suitable flag and a balanced conditional can carry an older loan?
4. How does `Loans::check_join` handle two owners exchanged in one arm when the same live reference survives both exits?
5. What goes wrong in `sample 0 IF dup drop THEN` before either engine can act on the literal zero?
