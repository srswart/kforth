---
advance:
  id: "ADV-HOSTS-003"
  title: "Verify portable image results and failed-edit recovery"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "bindings", "checker", "runtime", "backend", "repl", "web", "core"]
  started_at: "2026-12-17T16:56:07.473122034+00:00"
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

Decide whether this first binding is ready to serve as a model for a second Rust library. See the [Phase 5 contract](../../../../docs/tech-direction/image-resources.md).

## Behavioral Change

A repeatable suite detects pixel drift across execution paths and a changed preview or owner after a rejected submission.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-HOSTS-003.
- [ ] Add the contract probe in `examples/` and run it via `tests/hosts.py` and `tests/browser.py`.
- [ ] Exercise the negative cases, host import boundary, independent instances and repeated resource release in Rust and browser tests.
- [ ] Wire the checks into the existing workflow and record the trial results and follow-up decision in the docs.

## Bug Fixes

None recorded.

## Automation Design and Oracle

Derive the expected red channel independently from the documented coefficients. Assert 178 for the compiled probe and 77 immediately before inversion. Check the raw alpha byte separately.

## Test Data and Environment

Use only synthetic quadrants and a generated non-square raster. Run fresh native and WASI commands, browser exports, and clean terminal and browser REPLs. Log Rust, Wasmtime and Chromium versions.

## Control Validation

Require a deliberately wrong expected byte to fail. Restore the independent answer and rerun. Inject an invalid coordinate after a real mutation and compare the saved bytes, dictionary and canvas.

## Stability and Operations

Use a fresh page and session per case. Await decode and commit events without fixed sleeps. Run the same fixtures twice, fail on missing hosts and keep the existing compiler and browser suites in CI.

## Risk + Rollback

The compiler and interpreter could agree on the same defect. Visual similarity alone could hide an off-by-one change.

Keep the old host cases and isolate any unreliable new test. Leave the milestone open until the failing case is reproducible or resolved.

## Evidence

- [ ] Capture the incorrect-result control, the correct result on all five paths and exact diagnostics or rollback assertions for invalid cases.
- [ ] Record tool versions, image dimensions, iterations, release Wasm size, timing method, memory observations and whether the provisional limits need adjusting.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- How does an independent expected byte expose drift in both execution paths?
- Which assertion distinguishes a rollback after a write from a checker rejection before execution?
