---
advance:
  id: "ADV-CHECKER-019"
  title: "Check clause purity through calls and token flow"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "bindings"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T01:13:15Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 110
  risk_flags: []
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
      rationale: "The previous walk collected only spawn targets. Parameterizing it and rejecting unresolved flow are part of the purity policy itself."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-CHECKER-018](ADV-CHECKER-018.md), [ADV-BINDINGS-004](ADV-BINDINGS-004.md).

Establish a stricter, transitive purity check for private clauses and assumptions.

## Behavioral Change

Accept a pure comparison through a helper. Reject hidden printing, mutation, mutable global reads, UI, task or channel work and an unresolved token call, even behind a branch.

## Implementation Tasks

- [x] Inspected `src/checker/workers.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Reuse token-flow edges with a clause-specific allowlist. Inspect binding effects and verify all shared loans end inside the clause.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

A syntactically valid flag could print or inspect mutable state. The checker now rejects these effects before a runner starts.

## Risk + Rollback

Worker eligibility permits effects unsuitable for a predicate. Disable indirect clause calls and fail closed on unknown targets.

## Evidence

- [x] `cargo test --lib contract_purity` passed for pure tokens, an impure branch, hidden output, cell access, UI, binding, channel and task cases.
- [x] Verified [Lesson 113](../../../../docs/learning/phase-20b.md#113--can-a-token-hide-output) and the [host controls](../../../../docs/evaluations/phase-20b.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-CHECKER-019.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 368 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20b.md) records the environment and limits. The combined phase scored 110 at `9742615` relative to `c869a31`. Review the focused commits below separately. The order keeps one language change traceable across the shared checker, interpreter and both emitters.

## Changes Made

Shared the worker token-flow walk with predicate checking and followed helpers, loops and dispatch. Applied a positive list of pure operations and reviewed bindings to preconditions, guarantees and assumptions. See `bacc437` and `d7bc3f1`.

## Check for Understanding

1. What are the possible targets after `1 if ' quiet else ' loud then`?
2. Which edges does `src/checker/workers.rs` follow from a token that crosses a loop back edge?
3. Why would an allowlist based only on the number of returned integers admit a printing helper?
4. How can a channel test distinguish a rejected effect from using the wrong endpoint?
5. How would you decide whether a new Rust binding with a shared argument may enter a predicate?
