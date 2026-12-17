---
advance:
  id: "ADV-CORE-002"
  title: "Build isolated native, browser and WASI artifacts through Cargo"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "hosts"]
  started_at: "2026-12-17T10:21:23Z"
  implementation_completed_at: 2026-12-17T10:53:00.755499932Z
  review_time_estimate_minutes: 81
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 40
  risk_flags: ["public_api", "new_dependency"]
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: New module with an existing interface for integration.
    tdd:
      status: applied
  status: complete
---

## Objective

Let a developer select the host from the command line and reliably identify the newly built artifact.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract).

## Behavioral Change

- The same examples/math.kf builds for native, wasm and wasi. A successful build prints the selected executable or module path.
- Invalid source fails before Cargo. Missing target support and Cargo failures produce actionable errors without a success path.

## Planned Implementation Tasks

- [x] Create or confirm the feature branch for ADV-CORE-002.
- [x] Isolate process execution behind a driver function for tests.
- [x] Test argument mapping, two inputs with the same basename, a failed rebuild after success and a missing target.
- [x] Add examples/math.kf and connect checking, Rust generation and Cargo execution in src/driver/.
- [x] Separate generated packages by source identity and target under target/kforth/. Read artifact paths from Cargo build messages and check process status.

## Bug Fixes

No defects recorded.

## Risk + Rollback

Overlapping output paths or cached files could return the wrong module after a failed build.

Disable build dispatch and preserve the standalone check command.

## Evidence

- [x] Record preparatory tidying separately or explain why none was needed.
- [x] Capture the failing test and its passing rerun with the implementation.
- [x] Build math.kf three ways. Record distinct paths and verify that a subsequent failed build reports no artifact.

## CI Evidence Notes

Verified locally. No remote CI run recorded. The checkout has no ARRIVE ruleset bundle or lock for PR rule evaluation or attestation.

## Changes Made

### 2026-12-17

- Started on `work` with a standalone checker and the existing math fixture. The native CLI build test in 6ab05f9 failed with the previous unavailable-stage diagnostic. The integration point needed no preparatory refactoring.
- Added Cargo invocation, package locking and JSON message handling in `src/driver/build/mod.rs` with `serde_json` in `Cargo.toml` and `Cargo.lock`. Updated target dispatch in `src/driver/mod.rs`.
- All 26 tests passed. `tests/build.rs` ran two same-named programs from paths with spaces, including a wrapping overflow case. A failed rebuild returned status 1 and empty stdout.
- Nine concurrent CLI builds produced three paths below `target/kforth/<source-id>/`. The native executable ended in `native/target/x86_64-unknown-linux-gnu/release/program`. Modules ended in `wasm/target/wasm32-unknown-unknown/release/program.wasm` and `wasi/target/wasm32-wasip1/release/program.wasm`.

## Check for Understanding

- Why does `prepare` keep a file lock through the build when Cargo also takes locks?
- Why does `artifact` inspect filenames for a browser library and the executable field for a WASI command?
