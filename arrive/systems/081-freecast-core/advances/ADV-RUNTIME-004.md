---
advance:
  id: "ADV-RUNTIME-004"
  title: "Interpret only the chosen branch and preserve session state"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "repl", "hosts", "core"]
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

[Phase 6C](../../../../docs/roadmap.md#phase-6c) · [Conditional design](../../../../docs/tech-direction/phase-6.md#6c--conditional-execution-with-ownership-checking) · Depends on [ADV-CHECKER-008](ADV-CHECKER-008.md)

Execute the checked branch mappings in `src/runtime` while preserving the caller prefix, work limits and interactive rollback.

## Behavioral Change

Zero takes the false arm. Nonzero flags select the true arm. A fault in a skipped arm has no runtime effect. A selected fault cancels the entire submission.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-RUNTIME-004.
- [ ] Use checked value IDs to select the taken arm and move its results into the continuation without implicitly cloning owners.
- [ ] Carry the active frame height and charge executed work to the existing budget. Handle nested blocks without resetting limits.
- [ ] Exercise definitions, expressions and committed state through `src/repl` and the real terminal.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Eager evaluation could mutate a resource or exhaust the budget on an untaken path. Disable conditional execution in the interpreter while retaining the checked representation.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Run `77 0 IF 1 0 / ELSE 7 THEN` and expect `[ 77, 7 ]`. Change the flag to 2 and require a division error with the earlier session intact.
- [ ] Check nested `depth` queries and a skipped image mutation. Use an actual pixel read to verify rollback after a selected mutation faults.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What happens to the prefix 77 and the flag when the false arm runs?
2. Where does `src/runtime` install the selected result before the next instruction?
3. How would a skipped division distinguish a branch from evaluating both arms and selecting a value?
4. How would you expose a reset instruction budget inside nested conditionals?
