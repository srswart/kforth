---
advance:
  id: "ADV-CORE-008"
  title: "Package approved crate dependencies for reproducible offline builds"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "backend", "bindings", "web"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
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
  facets: [software]
  work_products: [production_code]
  status: planned
---

## Objective

[Phase 9](../../../../docs/roadmap.md#phase-9) · [Rust integration](../../../../docs/solution-intent.md#portability-and-rust-integration) · Depends on [ADV-BINDINGS-002](ADV-BINDINGS-002.md)

Specify how a reviewed crate and its features reach generated programs and the interactive engines on each target.

## Behavioral Change

After dependency preparation, builds can run offline with a known dependency set. A missing or incompatible dependency fails clearly. A pure arithmetic program keeps its minimal generated manifest.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CORE-008.
- [ ] Trace binding use from checked definitions through `src/backend`, including indirect call targets. Use compiler-owned manifest entries. Ignore untrusted source text as a source of Cargo settings.
- [ ] Record exact versions, features, transitive resolution, license review, build scripts and target support. Choose and test a lockfile or vendoring strategy for disposable packages and the workspace.
- [ ] Extend `src/driver/build` while preserving its build lock and offline mode. Detect changed dependencies and stale outputs. Report a missing dependency or unsupported target with a repair instruction.
- [ ] Exercise the native compiler, `wasm32-wasip1`, `wasm32-unknown-unknown` and the separately built browser interpreter. Use the existing image package and a local fixture before introducing a new external dependency.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

The workspace lockfile alone may leave a separately generated Cargo package free to resolve different transitive dependencies. Fall back to the current image-only packaging and keep new registrations disabled until offline resolution is repeatable.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] From prepared inputs, rebuild in fresh directories with networking disabled. Inspect resolved versions and features, then compare the manifests of an arithmetic program and a program that needs a binding.
- [ ] Withhold a required fixture after a successful build. Verify a clear failure and confirm that no earlier artifact is reported as the new result. Test an incompatible target separately.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Why might a workspace build and a generated package resolve different versions of the same crate?
2. How would you tell whether a word reachable only through an execution token brought in its required dependency?
3. What test would catch accidentally returning a previous Wasm file after a failed build?
4. Which preparation step could be missing if an offline build works on the developer machine and fails on a fresh runner?
