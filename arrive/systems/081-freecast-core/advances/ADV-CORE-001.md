---
advance:
  id: "ADV-CORE-001"
  title: "Establish the kforth command line and Rust package"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core"]
  started_at: "2026-12-13T09:18:38.600582+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: planned
---

## Objective

Give contributors a reproducible starting point and reserve all three target names from the first build.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract).

## Behavioral Change

After this advance:

- Cargo builds a single kforth binary and library. Help lists check, build and the native, wasm and wasi targets.
- Invalid flags, missing inputs and unavailable compilation stages fail clearly. No placeholder command reports a successful compilation.

## Planned Implementation Tasks

- [ ] Create or confirm the feature branch for ADV-CORE-001.
- [ ] Check the repository layout and isolate any preparatory cleanup.
- [ ] Write CLI tests for help, the default native target, explicit targets, missing files and invalid options.
- [ ] Add Cargo.toml, Cargo.lock, src/main.rs, src/lib.rs and src/driver/. Separate argument and file handling from the compiler.
- [ ] Document the tested Rust toolchain, both rustup Wasm targets, Wasmtime and a headless browser in docs/.

## Bug Fixes

No defects recorded.

## Risk + Rollback

A stub that returns success could give later tests a false positive.

Revert the initial package and CLI together, retaining the design documents.

## Evidence

- [ ] Record preparatory tidying separately or explain why none was needed.
- [ ] Capture the failing test and its passing rerun with the implementation.
- [ ] Run cargo test and compare help and error exit codes with the documented interface.

## CI Evidence Notes

Attach the CI run or record external results with `arrive evidence record` after `arrive pr check --strict`.

## Changes Made

Implementation pending.

## Check for Understanding

- Where in src/driver/ is the default target selected?
- What stops an unimplemented build from reporting an artifact?
