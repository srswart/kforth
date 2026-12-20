---
advance:
  id: "ADV-PACKAGES-002"
  title: "Resolve shared dependencies and lock exact sources"
  system: "081-freecast-core"
  primary_component: "packages"
  components: ["packages", "core", "syntax"]
  started_at: "2026-12-19T13:10:00Z"
  implementation_completed_at: 2026-12-20T13:53:18Z
  review_time_estimate_minutes: 163
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 91
  risk_flags: [public_api, new_dependency]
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

[Phase 19](../../../../docs/roadmap.md#phase-19) · [Design reference](../../../../docs/tech-direction/packages.md#dependency-resolution-and-locking) · Follows [ADV-PACKAGES-001](ADV-PACKAGES-001.md)

Build a deterministic dependency graph and a reviewable lock file from a bounded set of local package versions.

## Behavioral Change

Clean builds use the same dependency contents and module order until an explicit update changes the selection.

Exact and caret requirements select one version per package. Separate create, locked and update operations keep old selections stable when newer candidates appear. The lock records the exact manifest and source bytes with SHA-256.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Specify version constraints, tie breaking, transitive visibility and conflict messages. Resolve the diamond in `examples/library` with both consumer orders.
- [x] Record exact versions, portable source identities, content digests and edges. Separate initial resolution, locked checks and explicit updates. Save changes atomically.

## Bug Fixes

The first search could report a version mismatch instead of the cycle in a compatible branch. The resolver now filters candidates before exploring them. An oversize lock reports the 4 MiB lock limit. The installer includes the MIT notice published as `LICENSE` by generic-array.

## Risk + Rollback

The [lock](../../../../examples/library/kforth.lock) pins exact bytes. Treat it as a reviewed input. An explicit update accepts changed source under the same version, so inspect its diff. Locked verification never writes. The local writer requires same-directory hard links for creation and atomic rename for replacement. Use one updater at a time. The input directory is assumed stable during inspection.

To withdraw the feature, retain the [explicit inspector](../../../../examples/inspect_package.rs) and `--lib` route. Revert the resolver, lock example, fixture and digest dependency together. Convert caret requests to exact versions before using an earlier compiler. No existing build command reads the new file automatically.

## Evidence

- [x] Both orders of the two roots and all six catalog orders verified the same 666-byte lock. Reopening two relocated copies, including one with a renamed manifest, preserved the bytes. Independently verified all six SHA-256 digests. Both callers assemble identically to raw files with one Base. Combined gives 20 and difference gives 4. The caller cannot import transitive or private modules through `Resolution::assemble`.
- [x] Conflict diagnostics show the paths through Double and Triple. A cycle in declared requirements fails even without a matching source cycle. Changed manifests, public and private sources, lock lines and missing pins fail closed. Checked partial write recovery and competing creators on Linux. A 128-package chain resolved. A branch-heavy graph stopped at the 4,096 choice limit.
- [x] All 258 previous tests passed after the preparatory refactor. The new tests first failed to import the package API. The initial run passed four of five. The cycle diagnostic, published fixture and size boundary each have a passing regression check.

## CI Evidence Notes

Verified locally through `3ee4059`. Passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --locked --workspace --no-fail-fast` (267 including nine resolution tests), release builds, `node tests/perf/perf.test.mjs` (7), `python3 tests/installer.py -v` (4) and an offline `python3 dist/package.py` build. The browser example built for `wasm32-unknown-unknown`. Checked the library for `wasm32-wasip1`. `python3 tests/browser.py` passed 144 offline checks, including 69 CLI byte comparisons in worker and synchronous paths. Touch was emulated. No hosted run for this advance.

## Changes Made

The review score exceeds 60 for the combined API, locked dependency changes, failure controls and course material. Review the following commit groups separately. Portable bundles and CLI and browser integration remain planned.

1. `8bee366` opens the advance. `bfd719a` separates reading manifests from opening [selected sources](../../../../src/packages/mod.rs). `da63646` specifies [resolution](../../../../tests/resolution.rs).
2. `b8c65d9` adds [caret constraints](../../../../src/packages/manifest.rs), the [resolver](../../../../src/packages/resolution.rs), caller import checks and [lock operations](../../../../src/packages/lockfile.rs). It adds RustCrypto sha2 and updates the installer notices.
3. `95e3ac1` publishes the [runnable example](../../../../examples/lock_packages.rs). `333c8c1` and `f15aefa` cover snapshots, zero-major requirements and limits.
4. `383c5e2` and `27384af` explain [the contract](../../../../docs/tech-direction/packages.md#dependency-resolution-and-locking), [Lesson 94](../../../../docs/learning/phase-19.md#94--can-the-right-answer-hide-a-stale-lock) and [four checked exercises](../../../../docs/learning/checks.md#package-locks). `3ee4059` adds four [CFUNotes](../../../evidence/ADV-PACKAGES-002.json) alongside the planning observation. Next is [ADV-PACKAGES-003](ADV-PACKAGES-003.md).

## Check for Understanding

1. In the [example lock](../../../../examples/library/kforth.lock), why do two edges lead to a single Base? Trace `4 dup Double::scale swap Triple::scale +` and explain which modules the caller can import.
2. Where does the [resolver](../../../../src/packages/resolution.rs) stop and ordinary library assembly begin? If the caller imports neither scale module, what happens to an explicit Double root that needs a missing Base?
3. Using the [range and update tests](../../../../tests/resolution.rs), predict the selected Base after discovering 1.10.0 beside a locked 1.2.0. How does an exact request change the search? What can a solver conclude after exhausting its choices?
4. Why should a candidate that fails an existing constraint be filtered before exploring a [branch](../../../../src/packages/resolution.rs)? Construct a case where a cycle in a viable version would otherwise be hidden.
5. In the [writer](../../../../src/packages/lockfile.rs), two creators both observe an absent lock. Which filesystem operation decides the winner? Why does update use a different operation?
6. Suppose a transitive source acquires one blank line and its version stays the same. Which [lock line](../../../../examples/library/kforth.lock) changes? How would you test an interruption halfway through publishing the new bytes?
