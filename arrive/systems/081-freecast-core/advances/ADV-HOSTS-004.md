---
advance:
  id: "ADV-HOSTS-004"
  title: "Verify Rust binding results and rejection cases across all five paths"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "bindings", "web", "core"]
  started_at: "2026-12-18T06:08:14.117299643+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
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

[Phase 9](../../../../docs/roadmap.md#phase-9) · [Rust integration](../../../../docs/solution-intent.md#portability-and-rust-integration) · Depends on [ADV-BINDINGS-003](ADV-BINDINGS-003.md)

Make the first expanded crate integration reproducible for reviewers, learners and future binding authors.

## Behavioral Change

An automated check demonstrates the same behavior, input ownership and error handling across compiled and interactive paths. It detects a wrong result even if both engines share the same faulty wrapper.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-HOSTS-004.
- [ ] Extend `tests/hosts.py` and `tests/browser.py` with a common fixture and independently derived expected results. Check a fresh native executable, WASI module, browser module and both interactive engines.
- [ ] Verify signed cell display, byte encoding and owner reuse for the proposed checksum. Exercise rejected inputs and check that a failed submission preserves previous state.
- [ ] Smoke-test the standalone browser build without a network. Check that browser Wasm uses only the documented host interface. Retain a minimal arithmetic build as a dependency control.
- [ ] Document a reproducible command, the reference calculation and a deliberately incorrect result under `docs/learning/`. Separate the practice prompt from its solution and update the roadmap after acceptance.

## Bug Fixes

None recorded at planning time.

## Automation Design and Oracle

Use published vectors or an independent reference implementation. For CRC-32, compute expected bytes and results outside the Rust wrapper and compare their signed 32-bit interpretations. Check retained ownership separately from the numerical result.

## Test Data and Environment

Use empty input, a standard ASCII vector and a non-ASCII example. Record exact input bytes, targets, prepared dependency versions and test commands. Compile to fresh output directories.

## Control Validation

Change one expected bit for a single run and require the test to identify the failing case and host. Exercise a separate checker rejection before any compilation.

## Stability and Operations

Run with local inputs, isolated sessions and deterministic expectations. Preserve target, reference and actual values on failure. Report unavailable targets separately from passing checks.

## Risk + Rollback

Agreement between hosts alone can hide a shared implementation defect. Keep the existing host suite running and withhold the new binding from release if its results or recovery behavior diverge.

## Evidence

- [ ] Record the same independent answers on all five paths. Prove that a second read of the original input succeeds and that the arithmetic and image programs still pass.
- [ ] Run the deliberately incorrect expectation, show that the comparison fails, restore it and rerun. Demonstrate rejection of an invalid loan and a missing dependency.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Why can five matching answers still be wrong when the interpreter and compiler call one wrapper?
2. How can a positive reference result above the signed limit and a negative kforth cell represent the same bits?
3. Which pair of inputs would expose a wrapper that hashes characters using the wrong encoding?
4. How would you distinguish an offline dependency failure from a browser import error using the host checks?
