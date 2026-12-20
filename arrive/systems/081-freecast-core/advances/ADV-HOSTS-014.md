---
advance:
  id: "ADV-HOSTS-014"
  title: "Verify assertion failures and recovery across hosts"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "core", "repl", "web"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-20T18:47:37Z
  review_time_estimate_minutes: 25
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 99
  risk_flags: []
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

[Phase 20A](../../../../docs/roadmap.md#phase-20a) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-a)

Depends on [ADV-CORE-013](ADV-CORE-013.md).

Demonstrate assertion parity with an independent expected-result table and interactive rollback probes.

## Behavioral Change

Check `7 square -> 49`, its mutant `-> 48`, division by zero and a failed definition in the same corpus. Verify all five runner results and the preexisting terminal and browser stacks.

## Implementation Tasks

- [x] Inspected `tests/hosts.py` and the relevant CFUNotes on the working branch.
- [x] Prove the oracle detects the negative control before counting passing runs.
- [x] Extend `tests/browser.py` and the host suite with per-route counts, both trap classes and fresh and reused state.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

The first editor reuse control exposed an old test being executed with a fresh prompt. ADV-RUNTIME-010 fixed it and the browser check now protects that boundary.

## Automation Design and Oracle

The host oracle checks the results of the hand-written file and three specific wrong answers independently on every route.

## Test Data and Environment

Used a clean working directory and the synthetic fixture `examples/assertions.kf` with SHA-256 `f0c2c52415cb67af174d253d5106fa4af18d528194f4cc3bace70842a1539a87`. Tool versions are in the report.

## Control Validation

All five paths returned 15/15, 12/15 and 15/15. The changed square failed at line 8, column 5. Both invalid inputs failed checking on every path.

## Stability and Operations

Repeat from clean state and compare ordered results. Preserve the input revision and first divergent observation for the host suite owner.

## Risk + Rollback

Comparing implementations alone hides shared mistakes. Withdraw the parity claim and keep the failing fixture on its original route.

## Evidence

- [x] Verified three independent mutations, restoration at the same filename, two static rejections per path, terminal recovery and browser stack and output isolation.
- [x] Verified [Lesson 110](../../../../docs/learning/phase-20a.md#110--can-five-runners-all-be-wrong) and the [host controls](../../../../docs/evaluations/phase-20a.md).

## CI Evidence Notes

Local verification included formatting, strict Clippy, 354 Rust tests, the host and browser suites and focused five-runner controls. See the [commands, results and scope](../../../../docs/evaluations/phase-20a.md). The reviewability score of 99 covers the combined phase at `3a3c48f` relative to `6c44700`. Review the commits listed below separately.

## Changes Made

`eb82afd` added `examples/assertions.kf`, fixture classification and terminal, browser and host checks. `6593a39` added both static rejection controls and a browser regression for a saved suite.

## Check for Understanding

1. Which three incorrect outcomes produce the 12/15 result?
2. Where does `check_assertions` get the expected square independently of a backend?
3. How does restoring the same filename detect an accidentally reused program?
4. Why do the two static controls have no passing assertion count?
5. How could the browser still be wrong if the command reports 15 passes on every target?
