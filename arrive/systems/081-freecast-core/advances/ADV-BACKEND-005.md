---
advance:
  id: "ADV-BACKEND-005"
  title: "Experiment with direct Wasm emission from checked instructions"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "core", "hosts", "checker"]
  started_at: "2026-12-19T12:37:57Z"
  implementation_completed_at: 2026-12-19T12:49:57Z
  review_time_estimate_minutes: 150
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 81
  risk_flags: [concurrency]
  evidence: [tdd:red-green, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code, test_automation]
  practices:
    tidy_first:
      status: applied
    tdd:
      status: applied
    automation_control_validation:
      status: applied
  status: complete
---

## Objective

[Phase 15](../../../../docs/roadmap.md#phase-15) · [Build and host contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract) · Follows [ADV-HOSTS-007](ADV-HOSTS-007.md)

Test whether a small direct emitter changes the cost of generating and running correct Wasm.

## Behavioral Change

An opt-in experiment produces a validated Wasm module for a documented integer subset. Inputs outside the subset get an explicit diagnostic. Normal builds keep the Rust backend.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-BACKEND-005.
- [x] Choose the supported instruction set and export signatures. Consume the same checked operations as the Rust backend and preserve the existing validation boundary.
- [x] Emit and validate the module. Run matching browser exports through both routes and compare results, traps and artifact characteristics.
- [x] Repeat the baseline measurements and document what the experiment supports, where it fails and whether to extend it.

## Bug Fixes

Fixed the artifact path returned to callers outside the build directory. Separated the two extra Wasm traps from the successful REPL transcript cases.

## Risk + Rollback

Both routes accept only checked modules. Concurrent builds of one input and target use the same output lock. Validation precedes file publication. The fresh direct module replaces the previous one by rename. To roll back, select `--target wasm` and omit the comparison page when packaging.

The aggregate review spans the CLI, backend, binary kits, host checks and measurements. It is split by concern into tidying, failing tests, the emitter, the comparison page, test corrections and documentation. The emitter and its CLI are one working change because the CLI consumes the new Rust API.

## Evidence

- [x] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [x] Compare an exported integer calculation against independent answers and the Rust route. Include negative inputs and wrapping at the signed limit.
- [x] Reject an unsupported operation explicitly and a malformed source at the original checker. Report matched measurements even if no speedup appears.

## CI Evidence Notes

The [kforth workflow](../../../../.github/workflows/kforth.yml) runs compiler checks, benchmark controls, the host and browser suites and three installer jobs. The [comparison report](../../../../docs/evaluations/phase-15.md) links local raw observations. Timings are excluded from CI pass criteria.

Local release checks passed 207 Rust tests, both benchmark controls, 155 host checks, 95 browser checks and four installer tests. A clean source archive produced a Linux kit. Nine model-evaluation checks passed and the Phase 14 public control output was unchanged.

An extra differential check in Node 24 compared the 39 integer probes from the four arithmetic families (binary, division, range and unary). For each operand, it used −2147483648, −1024, −33, −1, 0, 1, 2, 3, 7, 31, 32, 46341 and 2147483647. The 21 binary, three ternary and 15 unary expressions agreed on 10,335 combinations. This is a cross-check between implementations. The browser fixtures supply independent answers.

## Changes Made

- Verified export and output-path refactoring in 8ce50cc with the original 206 Rust tests. The direct test in 9ff6922 failed on `Invalid build target: wasm-direct`. Rechecked after 60f1dd6 with an empty executable path and diagnostics from malformed files, loan errors, underflow and unsupported words.
- Accepted only the [documented subset](../../../../docs/tech-direction/prototype-contract.md#direct-wasm-experiment). Checked signed limits, flags, invalid shift counts, division traps, return-stack transfers and call ordering in Chromium on both compiler routes. Repeated the measurements with both backends on the same CLI.
- Built the offline demo with four modules matching the paired digests. Checked both examples, error handling, intermediate results and narrow screens at widths 1120, 390 and 320. The host-only trap probes in b908a76 preserve the successful REPL cases.
- Added [lessons 69 and 70](../../../../docs/learning/phase-15.md) and [four notes](../../../evidence/ADV-BACKEND-005.json) on integration and implementation choices.

## Check for Understanding

1. Predict the stack for `-2147483648 -1 /mod`. Why would a single signed i32 division instruction disagree?
2. Follow `build --target wasm-direct` from the checker to `write_module`. How does a caller in a different working directory open the right output?
3. If only exported words were emitted, what could `Op::Call(id)` refer to after a private helper was skipped?
4. Why did a valid test for a zero divisor fail the terminal replay? Compare `tests/hosts.py` with `check_parity` in `tests/browser.py`.
5. The median math batch is lower on the direct route. Which measured ranges prevent a claim of faster repeated execution?
