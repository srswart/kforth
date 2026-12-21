---
advance:
  id: "ADV-SYNTAX-010"
  title: "Parse goal declarations and vocabulary restrictions"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "repl"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T02:18:20Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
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
      status: applied
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-HOSTS-015](ADV-HOSTS-015.md).

Parse one goal signature with optional intent, restrictions, contracts and examples, preserving each source range.

## Behavioral Change

Continue an unfinished goal at the prompt. Reject duplicate `using:` lists, malformed `loops: allow` and a body placed after the assertions.

## Implementation Tasks

- [x] Inspected `src/syntax/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Keep body-only parsing separate from file declarations. Test reserved names, mixed case, module names and punctuation inside the intent string.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

A closing semicolon in a proposal can no longer introduce a second declaration. Duplicate options fail at the offending token.

## Risk + Rollback

A declaration inside candidate text can alter following source. Reject goal input while retaining standalone tests and laws.

## Evidence

- [x] `cargo test --lib goal_options` and `cargo test --test repl pending_goals` passed. A multiline declaration stayed pending until its terminator.
- [x] Verified [Lesson 122](../../../../docs/learning/phase-20c.md#122--where-is-the-body) and the [host controls](../../../../docs/evaluations/phase-20c.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-SYNTAX-010.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`ddaa7f6` shared assertion parsing. `4103493` and `59b2bda` cover the declaration, interactive continuation, options and a separate parser for a single candidate line.

## Check for Understanding

1. In `src/syntax/goals.rs`, what stops `using: dup +` before an assertion?
2. Which fields in `Goal` retain source locations for a diagnostic about a malformed loop option?
3. What could the text `dup + ; : bad ( -- ) ;` do inside a synthetic definition, and where is it rejected now?
4. How does the prompt distinguish a missing terminator from duplicate options?
5. What changes to the example in lesson 122 would permit subtraction as well as addition?
