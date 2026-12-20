---
advance:
  id: "ADV-HOSTS-015"
  title: "Verify contracts and law replay on all five paths"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "backend", "web", "tooling"]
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

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-WEB-020](ADV-WEB-020.md), [ADV-TOOLING-006](ADV-TOOLING-006.md).

Compare an independent contract oracle and seeded law trace across every test runner.

## Behavioral Change

A range violation must trap at the same clause on five paths. Verify an impure clause fails before execution, one seed yields the same minimized tuple and an erased build lacks test exports.

## Planned Implementation Tasks

- [ ] Inspect `tests/hosts.py` and the relevant CFUNotes on the working branch.
- [ ] Prove the oracle detects the negative control before counting passing runs.
- [ ] Capture per-route flags, diagnostics and state after failure. Add terminal, browser and editor controls including a vacuous law.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Automation Design and Oracle

Compare replay traces with predetermined inputs and expected clause locations.

## Test Data and Environment

Use synthetic controls in a clean workspace. Record fixture digests, tools and runner versions.

## Control Validation

Keep a valid ordered case, an invalid guarantee, a vacuous law and a statically impure clause.

## Stability and Operations

Repeat from clean state and compare ordered results. Preserve the input revision and first divergent observation for the host suite owner.

## Risk + Rollback

Matching flags can conceal different applicable inputs. Withdraw the replay claim if tuple or discard traces diverge.

## Evidence

- [ ] Archive positive and negative control results, expected outcomes and repeat-run traces.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which cases survive an ordered-bounds assumption?
2. Where should the comparison record the original and shrunk tuples?
3. Why might two matching failures still expose a replay bug?
4. How would you check an exported word with release checks disabled?
