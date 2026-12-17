---
advance:
  id: "ADV-HOSTS-001"
  title: "Prove arithmetic parity in a browser, Wasmtime and a native process"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "core"]
  started_at: "2026-12-17T10:22:06Z"
  implementation_completed_at: 2026-12-17T10:55:07.011785839Z
  review_time_estimate_minutes: 39
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 18
  risk_flags: ["new_dependency"]
  evidence: [tests:e2e, docs:updated]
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

Catch differences between a successful compilation and correct execution on each supported host.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract).

## Behavioral Change

- One documented command builds math.kf and checks actual results on all three hosts.
- The report identifies the host and distinguishes build, startup, trap and wrong-answer failures. A skipped host fails the run.

## Planned Implementation Tasks

- [x] Create or confirm the feature branch for ADV-HOSTS-001.
- [x] Define host adapters and independent expected values in tests/ for examples/math.kf.
- [x] Run the native executable, a headless browser page loading the module bytes and a Wasmtime command.
- [x] Demonstrate failure with a wrong expected result and a missing runner. Restore the correct oracle and run twice.
- [x] Document the command in docs/ and configure CI to run it.

## Bug Fixes

No defects recorded.

## Automation Design and Oracle

Require exit 0 and exactly 49 plus newline for both commands. In the browser assert square(12) = 144 and calculate(3, 4) = 49. Use fixed expectations independent of compiler output.

## Test Data and Environment

Use only the synthetic math example. Record rustc, target, Wasmtime and browser versions. Load fresh module bytes into a new page per run.

## Control Validation

Substitute 48 for 49 in the expectation, then simulate a missing runner. Each must fail. Restore both and require all three hosts to pass.

## Stability and Operations

Use isolated output directories, bounded process timeouts and explicit browser cleanup. Keep the three host results visible in CI.

## Risk + Rollback

A harness might load a cached module or silently count a missing browser as a pass.

Revert the runner integration and mark portability unverified pending a replacement run.

## Evidence

- [x] Record each host version and the passing results for two consecutive runs.
- [x] Capture failed negative controls and confirm the report identifies the affected host.

## CI Evidence Notes

Verified locally. No remote CI run recorded. The checkout has no ARRIVE ruleset bundle or lock for PR rule evaluation or attestation.

## Changes Made

### 2026-12-17

- Added `tests/hosts.py`, the `docs/development.md` setup and the push and pull request workflow in `.github/workflows/kforth.yml` on branch `work`. The workflow parsed and its shell scripts passed syntax checks. Execution was local.
- Expected 48 in place of 49 for a negative control. All three hosts reported wrong answers and the suite returned 1. Pointing `WASMTIME` at a missing executable produced a WASI startup failure and status 1 while the other hosts passed.
- Restored the expected result and runner. Two consecutive runs with rustc 1.100.1 on x86_64-unknown-linux-gnu each produced native and Wasmtime 36.0.6 stdout of exactly 49 plus newline. Chromium 156.0.8078.79 loaded a module with zero imports and returned 144 from square and 49 from calculate.

## Check for Understanding

- How does the temporary working directory in `tests/hosts.py` exclude artifacts from older runs?
- What happens to the suite exit code when Wasmtime fails to launch after two successful host checks?
