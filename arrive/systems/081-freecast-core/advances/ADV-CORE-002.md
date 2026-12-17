---
advance:
  id: "ADV-CORE-002"
  title: "Build isolated native, browser and WASI artifacts through Cargo"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "hosts"]
  started_at: "2026-12-17T10:21:23Z"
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

Let a developer select the host from the command line and reliably identify the newly built artifact.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract).

## Behavioral Change

After this advance:

- The same examples/math.kf builds for native, wasm and wasi. A successful build prints the selected executable or module path.
- Invalid source fails before Cargo. Missing target support and Cargo failures produce actionable errors without a success path.

## Planned Implementation Tasks

- [ ] Create or confirm the feature branch for ADV-CORE-002.
- [ ] Isolate process execution behind a driver function for tests.
- [ ] Test argument mapping, two inputs with the same basename, a failed rebuild after success and a missing target.
- [ ] Add examples/math.kf and connect checking, Rust generation and Cargo execution in src/driver/.
- [ ] Separate generated packages by source identity and target under target/kforth/. Read artifact paths from Cargo build messages and check process status.

## Bug Fixes

No defects recorded.

## Risk + Rollback

Overlapping output paths or cached files could return the wrong module after a failed build.

Disable build dispatch and preserve the standalone check command.

## Evidence

- [ ] Record preparatory tidying separately or explain why none was needed.
- [ ] Capture the failing test and its passing rerun with the implementation.
- [ ] Build math.kf three ways. Record distinct paths and verify that a subsequent failed build reports no artifact.

## CI Evidence Notes

Attach the CI run or record external results with `arrive evidence record` after `arrive pr check --strict`.

## Changes Made

Implementation pending.

## Check for Understanding

- Which part of src/driver/ maps wasi to wasm32-wasip1?
- How is a cached artifact excluded after an unsuccessful Cargo invocation?
