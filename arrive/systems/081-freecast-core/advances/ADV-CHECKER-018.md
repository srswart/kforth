---
advance:
  id: "ADV-CHECKER-018"
  title: "Resolve specification slots without changing word bodies"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax"]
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
      rationale: "Private slot binding introduced new behavior in the existing body checker without a preparatory refactor."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-SYNTAX-009](ADV-SYNTAX-009.md).

Bind names to fixed slots in private clauses and laws while ordinary bodies remain point-free.

## Behavioral Change

Reject an unused slot, `v` and `V` together, a result read in a precondition and an owned input read after consumption. Accept shared input inspection followed by a move in the body.

## Implementation Tasks

- [x] Inspected `src/checker/quotation.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Resolve input and output scopes, diagnose shadowing and type each clause and law as a single integer flag. Retain ordinary unnamed effects.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

The syntax-only version accepted unused names and skipped law type errors. Both now fail during checking.

## Risk + Rollback

A captured owner can change the body’s legal moves. Reject affected named forms and keep the ordinary effect checker.

## Evidence

- [x] `cargo test --lib contract_slots` passed the name, result-scope, single-flag and owner cases. The seed-7 probe checked a nested record on five paths.
- [x] Verified [Lesson 112](../../../../docs/learning/phase-20b.md#112--can-a-loan-survive-a-move) and the [host controls](../../../../docs/evaluations/phase-20b.md).

## CI Evidence Notes

Local checks included strict Clippy, 368 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20b.md) records the environment and limits. The combined phase scored 110 at `9742615` relative to `c869a31`. Review the focused commits below separately. The order keeps one language change traceable across the shared checker, interpreter and both emitters.

## Changes Made

Bound case-insensitive input and result names, kept ordinary bodies point-free and built fresh law probes from typed frames. Integer copies and temporary shared loans use ordinary checker rules. See `18bb0ff` and `2cfaaa4`.

## Check for Understanding

1. What does the private stack hold immediately after reading `s` in a String precondition?
2. Trace `read_slot` in `src/checker/contracts.rs` from a visible slot to its loan release at `len`. Which value stays hidden?
3. Why does `x i32 X i32` fail even if both spellings appear in clauses?
4. How would you repair a postcondition that reads the consumed input owner?
5. Which integers enter the probe for a record holding two records of two integers each?
