---
advance:
  id: "ADV-BACKEND-003"
  title: "Lower checked branches to safe Rust on all compiler targets"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "core", "hosts"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T07:41:17.912122139Z
  review_time_estimate_minutes: 41
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 19
  risk_flags: []
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e]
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

[Phase 6C](../../../../docs/roadmap.md#phase-6c) · [Conditional design](../../../../docs/tech-direction/phase-6.md#6c--conditional-execution-with-ownership-checking) · Depends on [ADV-CHECKER-008](ADV-CHECKER-008.md)

Translate the checked join into Rust control flow with the same integer flag convention and ownership rules as the interpreter.

## Behavioral Change

Generated native, WASI and browser Wasm programs run only the selected arm. The exported integer signature and caller-depth convention are unchanged.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-BACKEND-003.
- [x] Emit Rust conditional expressions or blocks in `src/backend/mod.rs`. Bind joined results once, including multiple intermediate stack values.
- [x] Preserve moves, drops, loan lifetimes and the hidden depth argument on nested calls. Avoid implicit clones of resources.
- [x] Exercise both flags in one compiled module and retain source locations for any rejected program.

## Bug Fixes

None recorded.

## Risk + Rollback

Using an equality test against only −1 could make noncanonical nonzero flags select the wrong arm. Reject builds containing branches until code generation is restored. Keep older words buildable.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Build a word equivalent to `IF 11 ELSE 22 THEN` for 0, 1, −1 and 2. Require 22 only for zero.
- [x] Compile a branch returning an image to a common pixel reader. Inspect the generated Rust for accidental copying and exercise a skipped trap on all three hosts.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- The emitter test failed before implementation at `7887f91`. Rust tests then passed. `python3 tests/hosts.py` passed all 36 runs with Chromium enabled. Native and WASI produced 937. The compiled browser module returned 16 expected results with no imports.
- Generated Rust binds a tuple of the differing values and marks a moved result mutable if a later operation borrows it exclusively. Tests inspect the source for accidental clones, and a second fixture distinguishes skipped division from a selected trap.
- The [caller depth experiment](../../../evidence/ADV-BACKEND-003.json) explains why the aggregate differs from a sum of isolated calls.

## Check for Understanding

1. What happens to 0, 1, −1 and 2 in `select-flag` if a generator tests only for −1?
2. How does `emit_word` find the locals that a Rust conditional must return when the two arms permute images?
3. Where must a `mut` binding appear when `conditional-text` borrows the joined string exclusively?
4. Why does `1 nested-depth` give 51 on its own but contribute 52 to the fixture’s main result?
5. What checks distinguish an actual skipped division from a browser module that never exported `trap-if`?
