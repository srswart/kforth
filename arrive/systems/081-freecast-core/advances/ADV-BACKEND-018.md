---
advance:
  id: "ADV-BACKEND-018"
  title: "Lower contract traps through Rust"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "checker"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T01:13:15Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 110
  risk_flags: ["public_api"]
  evidence: ["tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "The generated package already propagated checked errors. Contract-specific erasure and failure tracking have no behavior-preserving precursor."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-RUNTIME-011](ADV-RUNTIME-011.md).

Generate Rust-backed entry and exit checks on all instrumented call paths.

## Behavioral Change

Force the same failing guarantee on native, WASI and Rust-generated Wasm. Check a nested call, an exported word and an ordinary build with checks erased.

## Implementation Tasks

- [x] Inspected `src/backend/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Lower private clauses with source site identifiers. Keep entry integer copies live only as needed and ensure release erasure preserves the ABI.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

The first release comparison reached an unsupported check. Default and explicit off now remove predicate work before code generation.

## Risk + Rollback

A missed wrapper can bypass a contract. Reject instrumented Rust builds if coverage is incomplete.

## Evidence

- [x] `cargo test --lib rust_contracts` compared generated sources. `python3 tests/hosts.py` checked native, WASI and Rust-generated Wasm in all three flag configurations.
- [x] Verified [Lesson 115](../../../../docs/learning/phase-20b.md#115--why-save-an-integer-before-a-loop) and the [host controls](../../../../docs/evaluations/phase-20b.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-BACKEND-018.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 368 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20b.md) records the environment and limits. The combined phase scored 110 at `9742615` relative to `c869a31`. Review the focused commits below separately. The order keeps one language change traceable across the shared checker, interpreter and both emitters.

## Changes Made

Added Rust emission modes, source-site propagation and mandatory checks in test harnesses. Release emission selects a second lowering of the validated definitions with clauses removed. See `ccc38cd` and `876fd2d`.

## Check for Understanding

1. For `3 walk` what are x and r at the loop exit?
2. How do `src/checker/mod.rs` and `src/backend/mod.rs` select the erased word table?
3. Why can removing only the final comparison leave a trap in a release binary?
4. What private index could shift if a predicate alone instantiates a generic helper?
5. How would a two-build experiment detect an accidentally instrumented public export?
