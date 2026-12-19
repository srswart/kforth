---
advance:
  id: "ADV-BACKEND-009"
  title: "Link generated words, modules and typed execution tokens"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "syntax", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 70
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-8-execution-tokens) · Follows [ADV-BACKEND-008](ADV-BACKEND-008.md)

Resolve callable checked bodies across imports, compile-time expansion and concrete integer specializations.

## Behavioral Change

A generated word can be quoted and called by its existing stack effect. Private helpers remain private.

## Planned Implementation Tasks

- [ ] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Use `examples/dispatch.kf`, `examples/metaprogramming.kf` and two modules with equal local names. Inspect concrete calls in `compiled_words()`.
- [ ] Build a stable function map for bodies, declarations and private helpers. Dispatch only to compatible quoted targets and forward logical depth.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Skipping an entry can redirect every subsequent call. Restore rejection of the affected origins and token operations together.

## Evidence

- [ ] Verify `dispatch(1) = 43`, `dispatch(0) = 3` and `calculate(1) = 42` in the staged example. Compare the public export set.
- [ ] Reject forged integer tokens and incompatible effects in the checker. Confirm uncalled templates introduce no callable exports.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which integer and token are on the stack just before `execute` when `dispatch` receives zero?
2. Where does `src/backend/direct.rs` currently assume a word index equals a function index?
3. How could omitting a private definition make valid Wasm call the wrong word?
4. How would you distinguish two independently specialized helpers with the same short name?
