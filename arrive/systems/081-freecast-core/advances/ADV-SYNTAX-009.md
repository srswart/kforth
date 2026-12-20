---
advance:
  id: "ADV-SYNTAX-009"
  title: "Parse named effects, contract clauses and laws"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "repl"]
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

Depends on [ADV-HOSTS-014](ADV-HOSTS-014.md).

Represent typed names, preconditions, postconditions and law assumptions with file and prompt spans.

## Behavioral Change

Parse an ordinary anonymous effect unchanged. Continue a multiline `ensures{` and reject an unclosed `assume{` or misplaced clause at the correct token.

## Planned Implementation Tasks

- [ ] Inspect `src/syntax/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Separate clauses from existing staged fragments. Cover `requires{`, `ensures{`, `law:` and `assume{` as colliding definition names.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A signature ambiguity can break existing records. Gate named effects and preserve the anonymous parser.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which names are inputs in `( v i32 -- r i32 )`?
2. How does the parser separate a clause close from a quotation close?
3. Why must a misplaced assumption fail before type checking?
4. How would a comment containing `}` affect the continuation state?
