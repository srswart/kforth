---
advance:
  id: "ADV-HOSTS-008"
  title: "Verify task lifetimes and recovery across hosts"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "web", "runtime", "backend", "core"]
  started_at: "2026-12-18T16:05:58.475369341+00:00"
  implementation_completed_at: 2026-12-19T02:58:18.011426387Z
  review_time_estimate_minutes: 114
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 58
  risk_flags: ["concurrency"]
  evidence: [tests:unit, tests:integration, tests:e2e, automation:controls, docs:updated]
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

[Phase 12A](../../../../docs/roadmap.md#phase-12a) · [Concurrency design](../../../../docs/tech-direction/safe-concurrency.md) · Follows [ADV-RUNTIME-008](ADV-RUNTIME-008.md)

Verify that tasks finish or cancel within their scope and that portable results are independent of worker timing.

## Behavioral Change

A portable example and failure cases show which hosts run in parallel, which use cooperative scheduling and how both preserve ownership and recovery.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-HOSTS-008.
- [x] Compare the interpreter and compiled routes with independent answers for successes, rejections, cancellation, limits and channel closure.
- [x] Force completion in both orders and exercise worker startup failure, reset during a wait and repeated submissions. Track outstanding tasks and allocated bytes.
- [x] Add the example, counterexample, study questions and practice probes. Keep behavior checks separate from performance claims.

## Bug Fixes

A failed browser worker could wait for a delayed sibling until timeout. The first failed reply now releases the sibling before falling back.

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

- [x] Verify 500 on all five paths, then use an order-sensitive calculation to detect reversed handles. Check limits and cancellation on supported paths.
- [x] Discard a late reply after reset and repeat the test with new input. Verify no retained worker, charge or pending message survives teardown.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work` v0.11.0, Rust 1.100.1 on native x86_64 Linux, Wasmtime 36.0.6 and Chromium 156.0.8078.79 returned 500 and −300 across the five paths. `python3 tests/hosts.py` passed 137 checks plus seven command order controls run separately with `check_task_order`. Reversing the final subtraction produced +300 and was rejected. Compiled Wasm and WASI executed cooperatively.
- `python3 tests/browser.py` passed 90 checks, including the interactive failure fixtures, replay, worker teardown and offline touch. The additional narrow test at 320 px shows actual worker results for both ordered delivery and records. A failed child previously retained a delayed sibling. The control at de382d9 failed before c7818fb and now sees zero workers before releasing the stale result.
- The debug and release suites passed 199 tests each, including docs. The seven task tests passed at worker limits zero and one. The two-thread gate proves overlap on the native dispatcher. Snapshot owner counts, transfer limits and zero live job and worker counts give direct cleanup evidence. No browser speedup is inferred.
- Review in separate host fixtures, reversed-order controls, fault repair and documentation commits. Verified six lessons, eight correct practice answers and eight wrong controls against the terminal. All 104 prompts have unique keys. The host matrix and limits are in `docs/tech-direction/safe-concurrency.md`.

## Check for Understanding

1. How does the deliberately reversed program expose a bug hidden by the sum?
2. When the first worker reports an error, how can the held sibling test distinguish cancellation from timeout?
3. What do the native thread gates establish that two Web Worker replies cannot?
4. Why is a ten-second startup timeout a recovery choice and not a performance assertion?
5. Which measurements distinguish whole-page width from a clipped task example on a phone?
