---
advance:
  id: "ADV-HOSTS-008"
  title: "Verify task lifetimes and recovery across hosts"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "web", "runtime", "backend", "core"]
  started_at: "2026-12-18T16:05:58.475369341+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["concurrency"]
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

[Phase 12A](../../../../docs/roadmap.md#phase-12a) · [Concurrency design](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-RUNTIME-008](ADV-RUNTIME-008.md)

Verify that tasks finish or cancel within their scope and that portable results are independent of worker timing.

## Behavioral Change

A portable example and failure cases show which hosts run in parallel, which use cooperative scheduling and how both preserve ownership and recovery.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-HOSTS-008.
- [ ] Compare the interpreter and compiled routes with independent answers for successes, rejections, cancellation, limits and channel closure.
- [ ] Force completion in both orders and exercise worker startup failure, reset during a wait and repeated submissions. Track outstanding tasks and allocated bytes.
- [ ] Add the example, counterexample, study questions and practice probes. Keep behavior checks separate from performance claims.

## Bug Fixes

None recorded at planning time.

## Automation Design and Oracle

Compare fixed expected values, task identities, error categories and session state. For 10 squared minus 20 squared expect −300. A timeout alone cannot prove cancellation.

## Test Data and Environment

Use synthetic inputs and isolated sessions. Record runtime versions, worker availability, limits and executor selection for each path.

## Control Validation

Pair a valid transfer with a borrowed owner. Force reversed completion and replay an obsolete reply. Require the stale result to be ignored.

## Stability and Operations

Use deterministic barriers and bounded waits. Release every worker on failure. Keep a hosts test command and record unsupported execution modes separately.

## Risk + Rollback

The same scheduler bug can affect several hosts. Withhold the example and isolate the failing executor if it disagrees with a reference trace.

## Evidence

- [ ] Verify 500 on all five paths, then use an order-sensitive calculation to detect reversed handles. Check limits and cancellation on supported paths.
- [ ] Discard a late reply after reset and repeat the test with new input. Verify no retained worker, charge or pending message survives teardown.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. Why would adding the two squares miss an exchange of their handles?
2. Where can the host tests observe whether a task actually ran on a worker?
3. If cancellation restores the stack but capacity shrinks each run, what resource might be leaking?
4. How should a cooperative WASI result be reported when native workers overlap?
