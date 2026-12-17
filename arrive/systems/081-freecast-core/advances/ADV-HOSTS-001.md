---
advance:
  id: "ADV-HOSTS-001"
  title: "Prove arithmetic parity in a browser, Wasmtime and a native process"
  system: "081-freecast-core"
  primary_component: "hosts"
  components: ["hosts", "core"]
  started_at: "2026-12-17T10:22:06Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["new_dependency"]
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

Catch differences between a successful compilation and correct execution on each supported host.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract).

## Behavioral Change

After this advance:

- One documented command builds math.kf and checks actual results on all three hosts.
- The report identifies the host and distinguishes build, startup, trap and wrong-answer failures. A skipped host fails the run.

## Planned Implementation Tasks

- [ ] Create or confirm the feature branch for ADV-HOSTS-001.
- [ ] Define host adapters and independent expected values in tests/ for examples/math.kf.
- [ ] Run the native executable, a headless browser page loading the module bytes and a Wasmtime command.
- [ ] Demonstrate failure with a wrong expected result and a missing runner. Restore the correct oracle and run twice.
- [ ] Document prerequisites and the repeatable command in docs/ and run it in CI.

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

- [ ] Record each host version and the passing results for two consecutive runs.
- [ ] Capture failed negative controls and confirm the report identifies the affected host.

## CI Evidence Notes

Attach the CI run or record external results with `arrive evidence record` after `arrive pr check --strict`.

## Changes Made

Implementation pending.

## Check for Understanding

- How do tests/ prove the browser invoked calculate with two arguments?
- What does the report show when Wasmtime is unavailable?
