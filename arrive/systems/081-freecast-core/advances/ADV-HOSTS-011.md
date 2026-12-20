---
advance:
  id: "ADV-HOSTS-011"
  title: "Verify direct Wasm against the portable language contract"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "backend", "web"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 35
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
  status: in_progress
---

## Objective

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract) · Follows [ADV-BACKEND-010](ADV-BACKEND-010.md), [ADV-BINDINGS-004](ADV-BINDINGS-004.md), [ADV-BACKEND-015](ADV-BACKEND-015.md)

Make every portable compiled browser case exercise both routes and inventory every exclusion by host capability.

## Behavioral Change

A contributor can see which exports, errors, outputs and state transitions agree and which interfaces belong to an interactive host.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Expand `tests/hosts.py` and `tests/browser.py` beyond integer examples. Inventory checked operations, declarations, imports and generated origins against positive and negative fixtures.
- [ ] Compare every portable case with independent expectations on both targets. Keep native, WASI and interactive checks. Fail on an uncovered case, silent fallback or stale artifact.

## Bug Fixes

No defect recorded at planning time.

## Automation Design and Oracle

Run equivalent exports on fresh and reused instances. Use specified answers, exact bytes and state traces as the oracle so a shared compiler error can fail both routes.

## Test Data and Environment

Pin local fixtures, release CLI, toolchains and browser version. Include multi-file programs and malformed source. Compile the direct leg in an environment without Cargo.

## Control Validation

Perturb a result and a getter in the comparison layer, then omit one registered case. Require three distinct failures before restoring the originals.

## Stability and Operations

Serialize stateful sequences, bound runaway cases and retain the source, arguments, backend and first difference. Rerun the complete suite after restoring controls.

## Risk + Rollback

An accidental filter could hide failures. Retain the original Rust suite and treat an unclassified case as a failed comparison.

## Evidence

- [ ] Publish a coverage table with zero unexplained gaps for the compiled browser contract, including helpers, library graphs, traps and repeated calls.
- [ ] Demonstrate detection of a changed result, a stale output pointer and a skipped case. Confirm REPL-only UI words remain outside both compiled targets.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Why can identical return values after a failed update still hide a storage bug?
2. Which case lists in `tests/hosts.py` must contribute to a complete comparison?
3. How would you distinguish a checker rejection from an unexpected runtime trap in the report?
4. What test should fail if a newly added portable word never reaches the direct compiler?
