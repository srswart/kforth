---
advance:
  id: "ADV-HOSTS-015"
  title: "Verify contracts and law replay on all five paths"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "backend", "web", "tooling"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T01:13:15Z
  review_time_estimate_minutes: 25
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 110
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

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-WEB-020](ADV-WEB-020.md), [ADV-TOOLING-006](ADV-TOOLING-006.md).

Compare an independent contract oracle and seeded law trace across every test runner.

## Behavioral Change

A range violation must trap at the same clause on five paths. Verify an impure clause fails before execution, one seed yields the same minimized tuple and an erased build lacks test exports.

## Implementation Tasks

- [x] Inspected `tests/hosts.py` and the relevant CFUNotes on the working branch.
- [x] Prove the oracle detects the negative control before counting passing runs.
- [x] Capture per-route flags, diagnostics and state after failure. Add terminal, browser and editor controls including a vacuous law.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

A generic expected trap could hide the wrong failure. A deliberately incorrect value now requires the exact clause and caller on every route.

## Automation Design and Oracle

Compare replay traces with predetermined inputs and expected clause locations.

## Test Data and Environment

Used temporary workspaces, a passing example and a five-fault control. Both digests and the tool versions are in the linked report.

## Control Validation

The oracle rejected a fabricated success before checking real builds. The ordered sample passed, the guarantee and vacuous law failed as expected and the impure clause failed statically.

## Stability and Operations

The same path produced identical diagnostics before and after the repair on all five routes. The host suite reports the first missing marker or differing trace.

## Risk + Rollback

Matching flags can conceal different applicable inputs. Withdraw the replay claim if tuple or discard traces diverge.

## Evidence

- [x] `python3 -u tests/hosts.py` passed 182 browser runs. The final focused rerun caught all five deliberate faults on every route and checked all 12 build-mode combinations.
- [x] Verified [Lesson 121](../../../../docs/learning/phase-20b.md#121--what-can-five-runners-miss-together) and the [host controls](../../../../docs/evaluations/phase-20b.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-HOSTS-015.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 368 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20b.md) records the environment and limits. The combined phase scored 110 at `9742615` relative to `c869a31`. Review the focused commits below separately. The order keeps one language change traceable across the shared checker, interpreter and both emitters.

## Changes Made

Pinned separate bounds and guarantee locations, expected draws, discards, minimized tuples, repeat runs and publication checks. See `4a57ecb` and `390d1ca`.

## Check for Understanding

1. Which result differs after the same writer is called in off and trap modes?
2. How does `check_contracts` in `tests/hosts.py` detect a falsely successful suite?
3. Why pin draw 182 as well as the first signed boundary?
4. What does replacing the expected trap with zero reveal that the original assertion cannot show?
5. How would you add a second seed without letting the implementation generate its own expected answer?
