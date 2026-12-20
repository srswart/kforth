---
advance:
  id: "ADV-HOSTS-014"
  title: "Verify assertion failures and recovery across hosts"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "core", "repl", "web"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 25
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [quality]
  work_products: [test_automation]
  status: planned
---

## Objective

[Phase 20A](../../../../docs/roadmap.md#phase-20a) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-a)

Depends on [ADV-CORE-013](ADV-CORE-013.md).

Demonstrate assertion parity with an independent expected-result table and interactive rollback probes.

## Behavioral Change

Check `7 square -> 49`, its mutant `-> 48`, division by zero and a failed definition in the same corpus. Verify all five runner results and the preexisting terminal and browser stacks.

## Planned Implementation Tasks

- [ ] Inspect `tests/hosts.py` and the relevant CFUNotes on the working branch.
- [ ] Prove the oracle detects the negative control before counting passing runs.
- [ ] Extend `tests/browser.py` and the host suite with per-route counts, both trap classes and fresh and reused state.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Automation Design and Oracle

Use a handwritten table of expected stacks and classified traps on each route.

## Test Data and Environment

Use synthetic controls in a clean workspace. Record fixture digests, tools and runner versions.

## Control Validation

A known-good square passes. A one-value mutation must fail at the changed assertion.

## Stability and Operations

Repeat from clean state and compare ordered results. Preserve the input revision and first divergent observation for the host suite owner.

## Risk + Rollback

Comparing implementations alone hides shared mistakes. Withdraw the parity claim and keep the failing fixture on its original route.

## Evidence

- [ ] Archive positive and negative control results, expected outcomes and repeat-run traces.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. How many runner outcomes should one assertion produce?
2. Where should the host suite obtain 49 independently of the compiler?
3. Which mutant detects a harness that always returns success?
4. How would a browser prompt expose leaked output even when all integer results match?
