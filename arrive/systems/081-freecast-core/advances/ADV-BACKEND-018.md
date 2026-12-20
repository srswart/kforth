---
advance:
  id: "ADV-BACKEND-018"
  title: "Lower contract traps through Rust"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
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

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-RUNTIME-011](ADV-RUNTIME-011.md).

Generate Rust-backed entry and exit checks on all instrumented call paths.

## Behavioral Change

Force the same failing guarantee on native, WASI and Rust-generated Wasm. Check a nested call, an exported word and an ordinary build with checks erased.

## Planned Implementation Tasks

- [ ] Inspect `src/backend/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Lower private clauses with source site identifiers. Keep entry integer copies live only as needed and ensure release erasure preserves the ABI.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A missed wrapper can bypass a contract. Reject instrumented Rust builds if coverage is incomplete.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. What must fail when `limit` returns 11 for bounds 0 and 10?
2. How does generated Rust preserve an integer after the body consumes it?
3. Why would checking only an exported wrapper miss a private helper?
4. How can a release artifact demonstrate that private clause code was omitted?
