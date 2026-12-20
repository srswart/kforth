---
advance:
  id: "ADV-BACKEND-016"
  title: "Emit isolated test entry points through Rust"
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
      rationale: "The backend already accepts a slice of linked words and can instrument managed calls with the existing task budget."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20A](../../../../docs/roadmap.md#phase-20a) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-a)

Depends on [ADV-RUNTIME-010](ADV-RUNTIME-010.md).

Produce test-only entry points for native, WASI and Rust-generated browser Wasm from the same checked cases.

## Behavioral Change

Run a division trap followed by a successful square. Report both results even when the first aborts its process. Compare a release export list with its pre-test baseline.

## Implementation Tasks

- [x] Inspected `src/backend/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Generate separate invocations for the two sides. Preserve ordered integer groups and classified failures across process or module boundaries.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Separate executable entry points from normal command startup. The test path initializes work limits even for a suite with no spawn instruction.

## Risk + Rollback

A fatal trap can lose the entire suite. Turn off Rust harness emission and report the unavailable path explicitly.

## Evidence

- [x] `rust_test_package_is_private_and_needs_no_main` compares ordinary sources with and without tests. Actual native, WASI and Wasm invocations recovered after division and budget errors.
- [x] Verified [Lesson 107](../../../../docs/learning/phase-20a.md#107--can-execution-continue-after-a-trap) and the [host controls](../../../../docs/evaluations/phase-20a.md).

## CI Evidence Notes

Local verification included formatting, strict Clippy, 354 Rust tests, the host and browser suites and focused five-runner controls. See the [commands, results and scope](../../../../docs/evaluations/phase-20a.md). The reviewability score of 99 covers the combined phase at `3a3c48f` relative to `6c44700`. Review the commits listed below separately.

## Changes Made

`87af1f9` failed to find `emit_tests`. `6e38fcc` added `src/backend/harness.rs` and taught `src/backend/mod.rs` to lower a test package for three Rust targets.

## Check for Understanding

1. Which ordered result slots must `1 2 swap` publish?
2. How does `Harness::new` keep checked call indices stable when it appends probe bodies?
3. Why is reading normal program output unsafe as a test result channel?
4. How can an empty result differ from a worker startup failure on the command path?
5. What prevents a source export from accidentally becoming a test entry point?
