---
advance:
  id: "ADV-CHECKER-020"
  title: "Resolve goals and confine candidate bodies"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "bindings"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T02:18:20Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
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
      rationale: "Existing lowering exposes the typed instructions needed for reachability."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-SYNTAX-010](ADV-SYNTAX-010.md), [ADV-STDLIB-005](ADV-STDLIB-005.md).

Resolve associated laws and validate a candidate as an ordinary bounded word in its declaration scope.

## Behavioral Change

Accept `>r max r> min` under a matching restriction. Reject self-reference, another goal, a later definition, hidden staging, a private import, a disallowed loop and token 25.

## Implementation Tasks

- [x] Inspected `src/checker/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Freeze permitted definitions, public imports, builtins and reviewed bindings. Check indirect reachability, effect, ownership and loan origins. Link later laws by resolved identity and preserve generated source spans.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Fixed a panic when classifying primitive operations and rejected malformed file assertions before publication.

## Risk + Rollback

Resolving against the final dictionary grants extra powers. Keep goals open if a target or association cannot be proven.

## Evidence

- [x] `cargo test --lib goal_scope` and `cargo test --lib reject_incomplete` passed. Separate module and record trials preserved qualified resolution and layout.
- [x] Verified [Lesson 123](../../../../docs/learning/phase-20c.md#123--can-a-helper-hide-a-side-effect) and the [host controls](../../../../docs/evaluations/phase-20c.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-CHECKER-020.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`d42de41` and `20b3e1c` freeze visible definitions, check indirect calls and associate laws by identity. `e94c679` and `37cd981` add surrounding tests and record layouts. `82ddc99` preserves diagnostic offsets in that scope.

## Check for Understanding

1. For `5 0 10`, which value sits on the return stack after `>r`?
2. Why can a helper visible below a goal be unavailable at its declaration?
3. Why does `vocabulary` in `src/checker/goals.rs` classify a primitive directly before walking helper calls?
4. How does `inspect` distinguish an independent expected result from one computed by the goal itself?
5. How would you separate a law that reaches two different goals?
