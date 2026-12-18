---
advance:
  id: "ADV-HOSTS-004"
  title: "Verify Rust binding results and rejection cases across all five paths"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "bindings", "web", "core"]
  started_at: "2026-12-18T06:08:14.117299643+00:00"
  implementation_completed_at: 2026-12-18T13:58:39.760995464Z
  review_time_estimate_minutes: 46
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 21
  risk_flags: []
  evidence: [tests:integration, tests:e2e, docs:updated]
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

[Phase 9](../../../../docs/roadmap.md#phase-9) · [Rust integration](../../../../docs/solution-intent.md#portability-and-rust-integration) · Depends on [ADV-BINDINGS-003](ADV-BINDINGS-003.md)

Make the first expanded crate integration reproducible for reviewers, learners and future binding authors.

## Behavioral Change

An automated check demonstrates the same behavior, input ownership and error handling across compiled and interactive paths. It detects a wrong result even if both engines share the same faulty wrapper.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-HOSTS-004.
- [x] Extend `tests/hosts.py` and `tests/browser.py` with a common fixture and independently derived expected results. Check a fresh native executable, WASI module, browser module and both interactive engines.
- [x] Verify signed cell display, byte encoding and owner reuse for the proposed checksum. Exercise rejected inputs and check that a failed submission preserves previous state.
- [x] Smoke-test the standalone browser build without a network. Check that browser Wasm uses only the documented host interface. Retain a minimal arithmetic build as a dependency control.
- [x] Document a reproducible command, the reference calculation and a deliberately incorrect result under `docs/learning/`. Separate the practice prompt from its solution and update the roadmap after acceptance.

## Bug Fixes

None recorded.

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

- [x] Record the same independent answers on all five paths. Prove that a second read of the original input succeeds and that the arithmetic and image programs still pass.
- [x] Run the deliberately incorrect expectation, show that the comparison fails, restore it and rerun. Demonstrate rejection of an invalid loan and a missing dependency.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- On work, 3e921db extended the host and REPL suites. Signed zlib checks on all five paths returned −873187034 for ASCII 123456789, 0 for empty text and 235179326 for c3 a9. Reuse returned 9. Changing one expected bit produced a native examples/checksum.kf mismatch of −873187033 versus −873187034. The restored reference passed. [Reference and replay](../../../../docs/learning/phase-9.md#36-could-five-hosts-agree-on-a-wrong-answer).
- Withholding the cache after success rejected the checksum build without printing a stale path. Arithmetic still built. The checker, terminal and browser rejected the bad loan. Both Wasm modules had zero imports. Offline Chromium verified rollback and owner reuse on touch. [Evidence](../../../evidence/ADV-HOSTS-004.json).
- Rust 1.100.1, Wasmtime 36.0.6 and Chromium 156.0.8078.79 on Linux. Formatting and workspace Clippy passed with warnings denied. Frozen debug and release suites each passed 149 tests. The host suite passed 93 checks and the browser suite passed 66. After a picker timeout the harness used temporary files with the same assertions and timeout. Checked 484 documentation links and the eight v0.7.0 practice answers with controls.

## Check for Understanding

1. Why can all five paths agree on an incorrect checksum and how does tests/hosts.py catch a single flipped bit?
2. How can the unsigned reference 3421780262 and the signed kforth cell −873187034 represent the same bits?
3. Which byte sequences can display as the same accented letter and why would an ASCII-only test miss this?
4. How does the empty-cache test distinguish a missing crate from an unavailable Wasm target or a stale executable?
5. Which checks in tests/browser.py prove a failed operation preserves the owner, and how can you distinguish a rejected file from an automation timeout?
