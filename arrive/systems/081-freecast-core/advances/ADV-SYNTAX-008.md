---
advance:
  id: "ADV-SYNTAX-008"
  title: "Parse named tests and balanced assertions"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "repl"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-20T18:47:37Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 99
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
      rationale: "The existing token scanner already handles comments, literals and nested controls."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20A](../../../../docs/roadmap.md#phase-20a) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-a)

Depends on [ADV-TOOLING-005](ADV-TOOLING-005.md), [ADV-HOSTS-011](ADV-HOSTS-011.md).

Recognize `test:` as a private list of spanned assertions in files and interactive input.

## Behavioral Change

Continue after `T{ 7 square ->` at the prompt. Point at an unmatched opener at file EOF and reject a second arrow or trailing tokens after `trap`.

## Implementation Tasks

- [x] Inspected `src/syntax/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Parse delimiters only at assertion depth. Require a diagnostic at each old definition of `T{`, `->`, `}T` or `trap` in mixed case. Cover quoted arrows, comments and the existing rejection of `test:` in `src/syntax/tests.rs`.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Verified that file EOF highlights the opener, while a prompt with the same bytes requests another line. Mixed-case definition collisions are covered by `src/syntax/tests.rs`.

## Risk + Rollback

A greedy delimiter can consume a following definition. Disable the new top-level form and restore the earlier name table together.

## Evidence

- [x] `test_blocks_preserve_boundaries_and_prompt_continuation` covers a nested IF, a quoted separator, a closing marker in a comment and malformed declarations.
- [x] Verified [Lesson 104](../../../../docs/learning/phase-20a.md#104--which-arrow-divides-the-assertion) and the [host controls](../../../../docs/evaluations/phase-20a.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-SYNTAX-008.json) and its question link.

## CI Evidence Notes

Local verification included formatting, strict Clippy, 354 Rust tests, the host and browser suites and focused five-runner controls. See the [commands, results and scope](../../../../docs/evaluations/phase-20a.md). The reviewability score of 99 covers the combined phase at `3a3c48f` relative to `6c44700`. Review the commits listed below separately.

## Changes Made

`c34df2e` first failed at `test:` with an expected colon. `973feb9` added test syntax in `src/syntax/assertions.rs` and routed source and prompt input through it in `src/syntax/mod.rs`. All ten syntax tests passed.

## Check for Understanding

1. Where does `test: a T{ "->" drop -> }T ;` split and how many integers remain?
2. How does `test_token` choose between a continuation and an error location?
3. Why must an old definition of `TrAp` fail at its name even if all four test markers appear balanced?
4. Which token does the scanner see after `( }T )` and how could a raw string split fail here?
5. Which incomplete input in Lesson 104 can be repaired by another line and which cannot?
