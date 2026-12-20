---
advance:
  id: "ADV-HOSTS-016"
  title: "Verify offline resolution, invalidation and isolation"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "synth", "web", "tooling"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 25
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["caching"]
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

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-WEB-021](ADV-WEB-021.md), [ADV-TOOLING-007](ADV-TOOLING-007.md).

Prove deterministic offline resolution, restricted authority and read-only verification across environments.

## Behavioral Change

Resolve `limit` in two clean environments and compare selected source and hashes. Reopen after a law edit. Refuse a tampered lock, a hidden capability and a known direct limit without publishing.

## Planned Implementation Tasks

- [ ] Inspect `tests/hosts.py` and the relevant CFUNotes on the working branch.
- [ ] Prove the oracle detects the negative control before counting passing runs.
- [ ] Exercise all runners, terminal, offline playground and Zed. Trap any unexpected network access. Compare semantic fields separately from provenance dates and exercise rollback after interruption.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Automation Design and Oracle

Compare a hand-checked ordered interval calculation with two independent searches.

## Test Data and Environment

Use synthetic controls in a clean workspace. Record fixture digests, tools and runner versions.

## Control Validation

Allow a valid prior lock. Change one expected result and require the goal to reopen.

## Stability and Operations

Repeat from clean state and compare ordered results. Preserve the input revision and first divergent observation for the host suite owner.

## Risk + Rollback

A shared cache can fake independent resolution. Invalidate the run and repeat from isolated empty directories.

## Evidence

- [ ] Archive positive and negative control results, expected outcomes and repeat-run traces.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which fields should match even on different dates?
2. Where does the harness intercept an unexpected proposer call?
3. How would an unchanged helper effect mask a behavior regression?
4. Which negative control detects a build that merely trusts the lock?
