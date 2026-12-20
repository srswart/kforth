---
advance:
  id: "ADV-PACKAGES-001"
  title: "Define source package manifests and module ownership"
  system: "081-freecast-core"
  primary_component: "packages"
  components: ["packages", "syntax", "core"]
  started_at: "2026-12-19T13:10:00Z"
  implementation_completed_at: 2026-12-20T13:12:38Z
  review_time_estimate_minutes: 131
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 75
  risk_flags: [public_api]
  evidence: ["tidy:preparatory", "tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: applied
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 19](../../../../docs/roadmap.md#phase-19) · [Design reference](../../../../docs/tech-direction/packages.md) · Follows [ADV-STDLIB-005](ADV-STDLIB-005.md)

Describe a reusable local kforth library with a version, source files, public modules and declared dependencies.

## Behavioral Change

A project can name the library it needs and receive a located error for an invalid manifest or ambiguous module.

Format 1 uses a short line per declaration. The manifest names owned source files and the public modules expected from each exact dependency. An inspection example checks explicitly supplied manifests. Selection and locking follow in ADV-PACKAGES-002.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Write a versioned manifest specification and minimal examples for `Base`, `Double` and `Triple`. Separate package identity from the names used by `use:`.
- [x] Parse manifests as data under `src/packages/`. Validate file ownership, normalized relative paths, compatible language versions and ASCII-folded module identities with `src/libraries.rs`.

## Bug Fixes

A first reader checked only the final directory entry. It rejected a linked file but followed a linked parent directory. The [path test](../../../../tests/packages.rs) now exercises both. A second test exposed a diagnostic that pointed at the package instead of the second requested module. Its column moved from 10 to 32 on the same line.

## Risk + Rollback

The local reader trusts the caller to select manifest locations and assumes a stable checkout during inspection. It rejects malformed relative paths, symbolic links, resolved paths outside the package, nonregular files and oversize inputs. It reads only declared files. Direct dependencies must provide every requested module publicly. Explicit `--lib` input continues to bypass the package checks.

To roll back, remove the inspector, manifests, package tests and `packages` module export together. The syntax and library refactor is independent. No lock file, persistent state or CLI format needs migration.

## Evidence

- [x] Inspect [Base](../../../../examples/library/base.kfp), [Double](../../../../examples/library/double.kfp) and [Triple](../../../../examples/library/triple.kfp) in different orders. The inspector reports version 1.0.0, the public names and source paths. Assembly of the loaded text equals assembly of the explicit sources. The REPL gives 20 and 4. Both callers returned the same answers through `--lib` for native, WASI, Rust-backed Wasm and direct Wasm.
- [x] Check malformed or duplicate fields including a CRLF input with a multibyte comment, language incompatibility, conflicting names and files, wrong or missing providers, a private import, header mismatches, an extra module and directory escapes. An unlisted second definition has no effect. Combined source size 65,536 bytes passes and 65,537 fails.
- [x] All 250 existing tests passed after the preparatory refactor. New tests first failed to import `kforth::packages`. Five of six then passed before the directory link fix. The location regression failed before the span fix. All eight package tests now pass.

## CI Evidence Notes

Local verification through `70ca14d`. Passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (258), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (7) and `python3 tests/installer.py -v` (4). Built the release inspector and the `kforth_web` example for `wasm32-unknown-unknown`. Checked the library for `wasm32-wasip1`. Ran the documented commands and checked all four practice cases and wrong alternatives. No hosted run for this advance.

## Changes Made

The aggregate review score exceeds 60. The parser, source reader, their failure cases and course material describe one public contract. Review these groups separately. The remaining Phase 19 advances stay planned.

1. `743c674` opens the advance. `20094dd` shares module parsing and [library name comparisons](../../../../src/libraries.rs) without changing semantics.
2. `4fd456a` specifies the three manifests and [ownership tests](../../../../tests/packages.rs). `5783c8c` introduces the [data parser](../../../../src/packages/manifest.rs) and [local loader](../../../../src/packages/mod.rs).
3. `a7f2c1f` and `51d28cc` test the aggregate limit and locate dependency errors. `d0c49fe` adds the [inspector](../../../../examples/inspect_package.rs).
4. `6a9e126` documents [format 1](../../../../docs/tech-direction/packages.md). `8e8f177` adds [Lesson 93](../../../../docs/learning/phase-19.md) and [four practice answers](../../../../docs/learning/checks.md#source-packages). `70ca14d` preserves [five CFUNotes](../../../evidence/ADV-PACKAGES-001.json). Next is [ADV-PACKAGES-002](ADV-PACKAGES-002.md).

## Check for Understanding

1. Using [Double](../../../../examples/library/double.kfp) and [Triple](../../../../examples/library/triple.kfp), trace `99 4 dup Double::scale swap Triple::scale +`. Why does qualifying a call work even when a bare `scale` fails?
2. In the [manifest parser](../../../../src/packages/manifest.rs), what evidence would disappear if the parser overwrote a repeated version before validating it? Where should the diagnostic point after a UTF-8 comment and CRLF?
3. Compare `public BEGIN step.kf` with `public Loop step.kf`. How does [the syntax helper](../../../../src/syntax/mod.rs) keep manifest names consistent with ordinary module declarations?
4. Change the provider of Base in [double.kfp](../../../../examples/library/double.kfp) to scale-triple. Which [ownership check](../../../../src/packages/mod.rs) rejects it even if all three modules exist with matching versions? Why can explicit files still give 8?
5. Which checks reject `src/./base.kf` and a well-spelled `src/base.kf` with a linked parent? Design another [path test](../../../../tests/packages.rs) that distinguishes string normalization from filesystem containment.
6. Given a package that owns two modules, how would you publish one and keep the other local? Where must the [loader](../../../../src/packages/mod.rs) enforce that boundary before the sources reach ordinary library assembly?
