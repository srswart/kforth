---
advance:
  id: "ADV-BACKEND-003"
  title: "Lower checked branches to safe Rust on all compiler targets"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "core", "hosts"]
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

Translate the checked join into Rust control flow with the same integer flag convention and ownership rules as the interpreter.

## Behavioral Change

Generated native, WASI and browser Wasm programs run only the selected arm. The exported integer signature and caller-depth convention are unchanged.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-BACKEND-003.
- [ ] Emit Rust conditional expressions or blocks in `src/backend/mod.rs`. Bind joined results once, including multiple intermediate stack values.
- [ ] Preserve moves, drops, loan lifetimes and the hidden depth argument on nested calls. Avoid implicit clones of resources.
- [ ] Exercise both flags in one compiled module and retain source locations for any rejected program.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Using an equality test against only −1 could make noncanonical nonzero flags select the wrong arm. Reject builds containing branches until code generation is restored. Keep older words buildable.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Build a word equivalent to `IF 11 ELSE 22 THEN` for 0, 1, −1 and 2. Require 22 only for zero.
- [ ] Compile a branch returning an image to a common pixel reader. Inspect the generated Rust for accidental copying and exercise a skipped trap on all three hosts.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What condition should `src/backend/mod.rs` emit for the flag 2?
2. Which Rust locals must remain in scope after both arms end?
3. Why can duplicating an image to satisfy the Rust compiler change the meaning of the source?
4. How would a nested `depth` probe expose a lost caller prefix?
