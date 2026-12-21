---
advance:
  id: "ADV-HOSTS-016"
  title: "Verify offline resolution, invalidation and isolation"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "synth", "web", "tooling", "core", "backend"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T02:18:20Z
  review_time_estimate_minutes: 25
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 120
  risk_flags: ["caching"]
  evidence: ["automation:controls", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [quality]
  work_products: [test_automation]
  practices:
    automation_control_validation:
      status: applied
  status: complete
---

## Objective

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-WEB-021](ADV-WEB-021.md), [ADV-TOOLING-007](ADV-TOOLING-007.md).

Prove deterministic offline resolution, restricted authority and read-only verification across environments.

## Behavioral Change

Resolve `limit` in two clean environments and compare selected source and hashes. Reopen after a law edit. Refuse a tampered lock, a hidden capability and a known direct limit without publishing.

## Implementation Tasks

- [x] Inspected `tests/hosts.py` and the relevant CFUNotes on the working branch.
- [x] Prove the oracle detects the negative control before counting passing runs.
- [x] Checked five runners, the prompt, the offline playground and Zed protocol. Compared semantic fields separately from dates and checked rollback. Traced a Linux solve for network calls. A live Zed session remains unverified.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

The host suite classifies the goal fixture separately so a missing solution cannot masquerade as an ordinary passing file. The negative oracle rejects a fake success.

## Automation Design and Oracle

Compare a hand-checked ordered interval calculation with two independent searches.

## Test Data and Environment

Used two fresh workspaces, a hand-calculated oracle and a fabricated answer. The linked report records tool versions and digests.

## Control Validation

Accepted the original lock. A changed expectation and a changed law each reopened the goal.

## Stability and Operations

Both searches chose the same source and semantic fields. Five routes replayed the saved body without changing any lock bytes.

## Risk + Rollback

A shared cache can fake independent resolution. Invalidate the run and repeat from isolated empty directories.

## Evidence

- [x] `python3 tests/hosts.py` passed 182 browser runs. The focused `check_goals` rerun passed seven checks on every route and kept the lock unchanged.
- [x] Verified [Lesson 134](../../../../docs/learning/phase-20c.md#134--could-the-test-accept-a-fabricated-success) and the [host controls](../../../../docs/evaluations/phase-20c.md).

## CI Evidence Notes

Local checks included strict Clippy, 385 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20c.md) records the environment and limits. The combined phase scored 120 at `d5dbb22` relative to `1306c89`. Review the focused commits below separately. The shared gate and format must stay consistent across the driver, prompt, browser and editor. Changes are split by advance for review.

## Changes Made

`d631662` compares isolated runs, records semantic hashes and tests the verified sample on five routes. `d5dbb22` records the reproducible results, limits and exercises.

## Check for Understanding

1. What do `5 clamp`, `-3 clamp` and `99 clamp` return?
2. How does `check_goals` in `tests/hosts.py` prevent the second solve from reading the first solution?
3. Why would checking only `[2, 1, 1]` accept a fabricated result?
4. Which field changes with wall time and which fields must agree across trials?
5. How would you add an independent input that challenges the guarantee between the endpoints?
