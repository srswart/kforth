---
advance:
  id: "ADV-RUNTIME-012"
  title: "Generate, replay and shrink law cases"
  system: "081-freecast-core"
  primary_component: "runtime"
  components: ["runtime", "checker", "repl", "core"]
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
      rationale: "The generated cases use the existing private probe interface. Extending it to receive typed field values changes execution."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-RUNTIME-011](ADV-RUNTIME-011.md).

Generate deterministic inputs for laws and reduce reproducible counterexamples.

## Behavioral Change

Replay the same 256 draws from a seed. Check signed boundaries and record fields. Flag 231 discards as vacuous, allow 230 and shrink a failure without breaking its assumption.

## Implementation Tasks

- [x] Inspected `src/runtime/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Version boundary ordering and seeded generation. Reset state per draw, count attempted and applicable cases and retain original and minimized tuples with the failure class.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

The initial runner omitted laws. A later shrink pass spent its budget on the first field, so reductions now revisit coordinates in rounds.

## Risk + Rollback

A smaller tuple can exhibit a different fault. Disable shrinking and retain the original replayable failure.

## Evidence

- [x] `cargo test --lib` covered generator order, state reset, the 230 and 231 boundary, zero applicable cases and record shrinking. Five runners preserved the seed-42 trace.
- [x] Verified [Lesson 117](../../../../docs/learning/phase-20b.md#117--what-makes-a-counterexample-smaller) and the [host controls](../../../../docs/evaluations/phase-20b.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-RUNTIME-012.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 368 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20b.md) records the environment and limits. The combined phase scored 110 at `9742615` relative to `c869a31`. Review the focused commits below separately. The order keeps one language change traceable across the shared checker, interpreter and both emitters.

## Changes Made

Added versioned edge and seeded draws, independent assumptions, strict discard accounting and bounded field-by-field reduction. See `5377031`, `ed6fbdd` and `703414e`.

## Check for Understanding

1. Which input follows the 181 fixed draws for seed 42 and width one?
2. How does `src/runtime/laws.rs` prevent a discarded tuple from running the body?
3. Why revisit the first field after reducing the second in `[2147483647, 127]`?
4. How would changing the threshold to at least 90 percent affect a batch of 100 attempts?
5. Can a candidate producing a false flag replace a witness that trapped on a contract, and why?
