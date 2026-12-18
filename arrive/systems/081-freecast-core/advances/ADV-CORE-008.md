---
advance:
  id: "ADV-CORE-008"
  title: "Package approved crate dependencies for reproducible offline builds"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "backend", "bindings", "web"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T13:48:24.825175078Z
  review_time_estimate_minutes: 39
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 17
  risk_flags: [public_api]
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "No preparatory refactor needed for this change."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 9](../../../../docs/roadmap.md#phase-9) · [Rust integration](../../../../docs/solution-intent.md#portability-and-rust-integration) · Depends on [ADV-BINDINGS-002](ADV-BINDINGS-002.md)

Specify how a reviewed crate and its features reach generated programs and the interactive engines on each target.

## Behavioral Change

After dependency preparation, builds can run offline with a known dependency set. A missing or incompatible dependency fails clearly. A pure arithmetic program keeps its minimal generated manifest.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CORE-008.
- [x] Trace binding use from checked definitions through `src/backend`, including indirect call targets. Use compiler-owned manifest entries. Ignore untrusted source text as a source of Cargo settings.
- [x] Record exact versions, features, transitive resolution, license review, build scripts and target support. Choose and test a lockfile or vendoring strategy for disposable packages and the workspace.
- [x] Extend `src/driver/build` while preserving its build lock and offline mode. Detect changed dependencies and stale outputs. Report a missing dependency or unsupported target with a repair instruction.
- [x] Exercise the native compiler, `wasm32-wasip1`, `wasm32-unknown-unknown` and the separately built browser interpreter. Use the existing image package and a local fixture before introducing a new external dependency.

## Bug Fixes

None recorded.

## Risk + Rollback

The workspace lockfile alone may leave a separately generated Cargo package free to resolve different transitive dependencies. Fall back to the current image-only packaging and keep new registrations disabled until offline resolution is repeatable.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] From prepared inputs, rebuild in fresh directories with networking disabled. Inspect resolved versions and features, then compare the manifests of an arithmetic program and a program that needs a binding.
- [x] Withhold a required fixture after a successful build. Verify a clear failure and confirm that no earlier artifact is reported as the new result. Test an incompatible target separately.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- On work, c90f5f9 failed to compile with E0560 (missing package lock). In 48e54c1 all 72 library and driver tests and workspace Clippy passed. The fixture detected an incompatible lock, a missing dependency with an old executable present and a missing target diagnostic. [Notes](../../../evidence/ADV-CORE-008.json).
- [Offline builds](../../../../docs/tech-direction/rust-bindings.md#frozen-packages) produced native, WASI and browser programs from fresh inputs. The image probe returned 178 on all three. The standalone interpreter had 334,390 Wasm bytes before adding a registry dependency.

## Check for Understanding

1. Why can a generated package select a different version even when the compiler workspace has a lockfile?
2. Trace a private word reached through `execute` to src/backend/dependencies.rs. What if only an unused template mentions the binding?
3. What distinguishes a frozen lock rejection from a stale executable in src/driver/build/tests.rs?
4. How would you prepare a new offline runner for the CLI and browser interpreter?
5. Which message points to a missing target library and which to a missing crate?
