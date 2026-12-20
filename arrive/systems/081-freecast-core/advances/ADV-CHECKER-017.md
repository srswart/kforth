---
advance:
  id: "ADV-CHECKER-017"
  title: "Check assertion stacks in independent frames"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax"]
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
      rationale: "The existing body checker accepts arbitrary input frames and already validates loans and the return stack."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20A](../../../../docs/roadmap.md#phase-20a) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-a)

Depends on [ADV-SYNTAX-008](ADV-SYNTAX-008.md).

Lower integer comparisons and expected traps into checked test instructions outside the production dictionary.

## Behavioral Change

Accept `T{ 1 2 -> 1 2 }T`. Reject an extra expected value, a leftover owner, a return-stack leak and `T{ drop -> trap }T` before execution.

## Implementation Tasks

- [x] Inspected `src/checker/mod.rs` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Build fresh frames per side. Track spans for `Assert` and `ExpectTrap` and keep test helpers out of public lookup.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

Test-only generic instances stay in a separate table. No test name or probe is added to the ordinary dictionary.

## Risk + Rollback

Leaking the left stack into the right hides underflow. Reject test declarations until independent frame checking is restored.

## Evidence

- [x] `assertion_frames_are_private_typed_and_balanced` rejects wrong arity, underflow, remaining owners, loans, return items and duplicated test names. The case file exercises a generic string identity.
- [x] Verified [Lesson 105](../../../../docs/learning/phase-20a.md#105--can-a-test-borrow-the-prompt-stack) and the [host controls](../../../../docs/evaluations/phase-20a.md).

## CI Evidence Notes

Local verification included formatting, strict Clippy, 354 Rust tests, the host and browser suites and focused five-runner controls. See the [commands, results and scope](../../../../docs/evaluations/phase-20a.md). The reviewability score of 99 covers the combined phase at `3a3c48f` relative to `6c44700`. Review the commits listed below separately.

## Changes Made

`e3429c6` exposed unchecked arity. `00ad5c5` added `src/checker/assertions.rs` and shared relocated name lookup in `src/checker/mod.rs`. Both files and submissions now validate every case.

## Check for Understanding

1. Which values remain before and after `nip` in the length assertion?
2. How does each call to `check_body` start independently in `src/checker/assertions.rs`?
3. Why can the checker reject `T{ drop -> trap }T` with 42 on the prompt stack?
4. Where do generic instances created only by tests live and what would ordinary builds emit if these leaked?
5. What distinguishes a successful empty stack from an expected runtime error in the checked plan?
