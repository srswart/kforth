---
advance:
  id: "ADV-CORE-013"
  title: "Run one test file on five targets"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "runtime", "backend"]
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
      rationale: "The CLI already shares source assembly and target parsing across file and project commands."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20A](../../../../docs/roadmap.md#phase-20a) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-a)

Depends on [ADV-BACKEND-016](ADV-BACKEND-016.md), [ADV-BACKEND-017](ADV-BACKEND-017.md).

Add `kforth test file.kf` and explicit native, wasi, wasm and wasm-direct targets.

## Behavioral Change

Run a file without `main`. A mismatch exits unsuccessfully with the file, assertion span, expected and actual stacks. Unsupported targets and missing runners produce different errors.

## Implementation Tasks

- [x] Inspected `src/driver/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Use the interpreter by default. Dispatch compiled tests to isolated harnesses, prevent stale artifact reuse and document tool requirements and exit behavior.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Distinguish language traps from missing tools, abnormal exits, timeouts and malformed results. Run a fresh process for each side and retain the artifact lock until all observations return.

## Risk + Rollback

A missing runner could appear as a passing suite. Withdraw the failing target and preserve the other explicit choices.

## Evidence

- [x] `test_command_checks_without_cargo_and_never_confuses_missing_tools_with_traps` exercises an empty PATH, invalid flags, absent suites, source spans, ordered mismatches and continuing to the next case.
- [x] Verified [Lesson 109](../../../../docs/learning/phase-20a.md#109--which-command-actually-tests-the-answer) and the [host controls](../../../../docs/evaluations/phase-20a.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-CORE-013.json) and its question link.

## CI Evidence Notes

Local verification included formatting, strict Clippy, 354 Rust tests, the host and browser suites and focused five-runner controls. See the [commands, results and scope](../../../../docs/evaluations/phase-20a.md). The reviewability score of 99 covers the combined phase at `3a3c48f` relative to `6c44700`. Review the commits listed below separately.

## Changes Made

`c7b2470` observed the usage message for a valid test. `fd1d12a` added `src/driver/test.rs`, `src/driver/run-tests.js` and a separate locked build path in `src/driver/build/mod.rs`.

## Check for Understanding

1. What does the CLI print for one mismatch followed by a successful case?
2. Which path does `finish` use when no target is provided?
3. Why must a missing Node executable fail a suite containing only expected traps?
4. What would happen if the driver released its file lock between observing the left and right sides?
5. Which host loads each Wasm target and where does the driver validate the number of returned integers?
