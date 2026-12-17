---
advance:
  id: "ADV-CORE-001"
  title: "Establish the kforth command line and Rust package"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "hosts"]
  started_at: "2026-12-13T09:18:38.600582+00:00"
  implementation_completed_at: 2026-12-17T10:34:42.230845432Z
  review_time_estimate_minutes: 10
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
  evidence: [tdd:red-green, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: New module with no existing logic to refactor.
    tdd:
      status: applied
  status: complete
---

## Objective

Give contributors a reproducible starting point and reserve all three target names from the first build.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract).

## Behavioral Change

The implementation has the following behavior.

- Cargo builds a single kforth binary and library. Help lists check, build and the native, wasm and wasi targets.
- Invalid flags, missing inputs and unavailable compilation stages fail clearly. No placeholder command reports a successful compilation.

## Planned Implementation Tasks

- [x] Create or confirm the feature branch for ADV-CORE-001.
- [x] Check the repository layout and isolate any preparatory cleanup.
- [x] Write CLI tests for help, the default native target, explicit targets, missing files and invalid options.
- [x] Add Cargo.toml, Cargo.lock, src/main.rs, src/lib.rs and src/driver/. Separate argument and file handling from the compiler.
- [x] Document the tested Rust toolchain, both rustup Wasm targets, Wasmtime and a headless browser in docs/.

## Bug Fixes

No defects recorded.

## Risk + Rollback

A stub that returns success could give later tests a false positive.

Revert the initial package and CLI together, retaining the design documents.

## Evidence

- [x] Record preparatory tidying separately or explain why none was needed.
- [x] Capture the failing test and its passing rerun with the implementation.
- [x] Run cargo test and compare help and error exit codes with the documented interface.

## CI Evidence Notes

Local tests only. The checkout has no ARRIVE ruleset bundle or lock for PR rule evaluation and attestation.

## Changes Made

### 2026-12-17

- Added the Rust package and `examples/math.kf` on branch `work`. There was no existing compiler code to tidy.
- All four `tests/cli.rs` tests failed against the empty binary in 15ab400. They passed with `src/main.rs` and `src/driver/mod.rs` in place. The tests run the executable with an empty search path.
- Documented prerequisites and commands in `docs/development.md`.

## Check for Understanding

- Which argument pattern in `src/driver/mod.rs` selects native by default?
- How does `tests/cli.rs` detect a build that prints an artifact path despite failing?
