---
advance:
  id: "ADV-SYNTAX-009"
  title: "Parse named effects, contract clauses and laws"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "repl", "checker"]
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
      rationale: "The existing scanner already preserved source spans. The new typed lookahead belongs with the syntax change."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-HOSTS-014](ADV-HOSTS-014.md).

Represent typed names, preconditions, postconditions and law assumptions with file and prompt spans.

## Behavioral Change

Parse an ordinary anonymous effect unchanged. Continue a multiline `ensures{` and reject an unclosed `assume{` or misplaced clause at the correct token.

## Implementation Tasks

- [x] Inspected `src/syntax/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Separate clauses from existing staged fragments. Cover `requires{`, `ensures{`, `law:` and `assume{` as colliding definition names.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

The old parser rejected the first slot at byte 6. Anonymous types continue to parse, and a misplaced opener now fails at its source token.

## Risk + Rollback

A signature ambiguity can break existing records. Gate named effects and preserve the anonymous parser.

## Evidence

- [x] `cargo test --lib syntax::` passed all 11 parser checks, including prompt continuation, missing delimiters and collisions.
- [x] Verified [Lesson 111](../../../../docs/learning/phase-20b.md#111--when-does-a-name-become-a-slot) and the [host controls](../../../../docs/evaluations/phase-20b.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-SYNTAX-009.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 368 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20b.md) records the environment and limits. The combined phase scored 110 at `9742615` relative to `c869a31`. Review the focused commits below separately. The order keeps one language change traceable across the shared checker, interpreter and both emitters.

## Changes Made

Added optional typed names and ordered private clauses to ordinary effects. Laws retain their module and source spans outside the word dictionary. See `9ec640a` and `809ce4a`.

## Check for Understanding

1. In `: plus ( x i32 -- r i32 ) ensures{ r x 1+ = } 1+ ;` which tokens belong to the body?
2. How does `src/syntax/contracts.rs` distinguish `i32` from `x i32`?
3. Which token should an editor underline in `( bad -- )` after trying a named slot?
4. How would you repair an `assume{` attached to an ordinary definition?
5. Why must a prompt and a complete file choose different spans for the same unfinished clause?
