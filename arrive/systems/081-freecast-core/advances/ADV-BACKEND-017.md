---
advance:
  id: "ADV-BACKEND-017"
  title: "Emit direct Wasm assertion probes"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "runtime", "checker"]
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
      rationale: "The direct emitter already has a wrapper and tick helper. A small emitter entry point can reuse them."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20A](../../../../docs/roadmap.md#phase-20a) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-a)

Depends on [ADV-RUNTIME-010](ADV-RUNTIME-010.md), [ADV-HOSTS-012](ADV-HOSTS-012.md).

Emit bounded direct Wasm probes with independent state and no Cargo dependency.

## Behavioral Change

Observe `[1, 2]` distinctly from `[2, 1]`. Trap after a buffer write, then verify an unchanged read in a fresh case and a clean production module.

## Implementation Tasks

- [x] Inspected `src/backend/direct.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Map harness indices separately from linked word IDs. Supply a bounded result channel and distinguish a guest trap from a module validation error.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Directly exported mutable globals failed MVP validation. Private slots and exported getters retain the original validator settings.

## Risk + Rollback

An extra helper can shift a token target. Remove harness entry points and reject direct test requests until index checks pass.

## Evidence

- [x] `direct_test_exports_include_ordered_result_slots_only_in_harnesses` checks getter coverage, typed execution, export isolation and byte equality of ordinary modules. The five-runner fixture checks state after a trap.
- [x] Verified [Lesson 108](../../../../docs/learning/phase-20a.md#108--can-a-single-result-hide-a-swap) and the [host controls](../../../../docs/evaluations/phase-20a.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-BACKEND-017.json) and its question link.

## CI Evidence Notes

Local verification included formatting, strict Clippy, 354 Rust tests, the host and browser suites and focused five-runner controls. See the [commands, results and scope](../../../../docs/evaluations/phase-20a.md). The reviewability score of 99 covers the combined phase at `3a3c48f` relative to `6c44700`. Review the commits listed below separately.

## Changes Made

`8680de6` lacked `emit_wasm_tests`. `2f7a1f6` added direct lowering in `src/backend/direct.rs` and shared the private harness layout. Only harness builds expose numbered probes and result getters.

## Check for Understanding

1. Which result slot holds 2 after `1 2 swap`?
2. How does the wrapper ensure a depth query starts with an empty caller prefix?
3. Why did exposing mutable result globals fail the MVP check before executing the division probe?
4. Why must getters follow the linked function declarations when a token dispatches to a user word?
5. Which test would reveal stale values after a trapping buffer write?
