---
advance:
  id: "ADV-BACKEND-019"
  title: "Preserve contract checks and rollback in direct Wasm"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "core"]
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
      rationale: "The existing direct wrapper already delayed commit. Failure globals and a caller local are required only by the new behavior."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-RUNTIME-011](ADV-RUNTIME-011.md).

Preserve contract checks across direct Wasm calls, typed dispatch and publication of state.

## Behavioral Change

Trigger a zero guarantee after writing output and a cell. A later call must observe no new text and the original value. Compare the reported clause with the interpreter.

## Implementation Tasks

- [x] Inspected `src/backend/direct.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Map private clause functions and failure sites without perturbing token indices. Place exit checks before the outer commit.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Direct emission initially rejected contract checks. It now emits instrumented modules and removes site getters in erased programs.

## Risk + Rollback

Publishing before checking leaks a failed result. Refuse direct contract builds until commit order is fixed.

## Evidence

- [x] `cargo test --lib direct_contracts` proved byte-for-byte erasure. Same-instance precondition and guarantee traps preserved 7 and published no text.
- [x] Verified [Lesson 116](../../../../docs/learning/phase-20b.md#116--when-can-a-wasm-export-commit) and the [host controls](../../../../docs/evaluations/phase-20b.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-BACKEND-019.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 368 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20b.md) records the environment and limits. The combined phase scored 110 at `9742615` relative to `c869a31`. Review the focused commits below separately. The order keeps one language change traceable across the shared checker, interpreter and both emitters.

## Changes Made

Preserved the incoming call offset through nested Wasm calls and typed dispatch. A false flag writes site information and traps before the wrapper commits. See `52106ee` and `2938b36`.

## Check for Understanding

1. What should `read` return after the instrumented writer fails on the same instance?
2. Trace the caller local through `execute` in `src/backend/direct.rs`. What would a nested helper overwrite without it?
3. Why are two passing fresh probes insufficient evidence for same-instance rollback?
4. Where can site globals be allocated without adding accidental result getters?
5. What should an external caller infer from a nonzero contract offset and a zero call offset?
