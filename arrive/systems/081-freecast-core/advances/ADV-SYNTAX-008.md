---
advance:
  id: "ADV-SYNTAX-008"
  title: "Parse named tests and balanced assertions"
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

[Phase 20A](../../../../docs/roadmap.md#phase-20a) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-a)

Depends on [ADV-TOOLING-005](ADV-TOOLING-005.md), [ADV-HOSTS-011](ADV-HOSTS-011.md).

Recognize `test:` as a private list of spanned assertions in files and interactive input.

## Behavioral Change

Continue after `T{ 7 square ->` at the prompt. Point at an unmatched opener at file EOF and reject a second arrow or trailing tokens after `trap`.

## Planned Implementation Tasks

- [ ] Inspect `src/syntax/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Parse delimiters only at assertion depth. Require a diagnostic at each old definition of `T{`, `->`, `}T` or `trap` in mixed case. Cover quoted arrows, comments and the existing rejection of `test:` in `src/syntax/tests.rs`.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A greedy delimiter can consume a following definition. Disable the new top-level form and restore the earlier name table together.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which token must close `T{ 1 -> 1` before the test terminator?
2. Where does the parser distinguish an arrow inside text from the separator?
3. Why should `: trap ( -- i32 ) 0 ;` get a migration diagnostic?
4. What should the prompt preserve if EOF arrives after one valid assertion and one incomplete assertion?
