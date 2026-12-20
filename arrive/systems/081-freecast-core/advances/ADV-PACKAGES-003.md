---
advance:
  id: "ADV-PACKAGES-003"
  title: "Bundle and verify portable offline dependencies"
  system: "081-freecast-core"
  primary_component: "packages"
  components: ["packages", "core"]
  started_at: "2026-12-19T13:10:00Z"
  implementation_completed_at: 2026-12-20T14:35:56Z
  review_time_estimate_minutes: 125
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 67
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

[Phase 19](../../../../docs/roadmap.md#phase-19) · [Design reference](../../../../docs/tech-direction/packages.md#portable-offline-bundles) · Follows [ADV-PACKAGES-002](ADV-PACKAGES-002.md)

Transport a locked project and its source closure between hosts without running install scripts or consulting a registry.

## Behavioral Change

A learner can move a project to a clean machine, verify its contents and see a useful error when a source is missing or changed.

Format 1 carries a caller, the canonical lock, and the exact manifests and files of the selected packages. Import into a fresh snapshot and verify the supplied lock before making the project available.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Specify deterministic entry order, encoding, size limits and the trust boundary of the supplied lock. Reuse the resolver to enumerate the precise source closure.
- [x] Implement bounded export and import in memory. Verify against the expected lock before activation and reject duplicate, absolute, escaping or linked entries.

## Bug Fixes

The first reader gave the same error for a changed byte and a missing file. It now identifies a checksum mismatch separately and still reports the logical source path and its manifest location.

## Risk + Rollback

The trusted lock covers the dependencies. The caller needs a separate review or a trusted digest of the whole file. A host should keep its current project until import returns a verified replacement. The reader performs no file operations. The example writes only a new destination after successful export.

To withdraw bundle support, remove the example, the bundle module and its tests together. Keep the previous lock API and source checkouts. No lock migration is needed.

## Evidence

- [x] Two relocated checkouts with reversed root and catalog orders and different stray files produced byte-identical Combined (2,291 bytes) and Difference (2,295 bytes) bundles. With no checkout, an empty PATH and unused home and cache directories, the built inspector reported Base, Double and Triple at 1.0.0 in both. Export also succeeded after deleting the source trees.
- [x] The [tests](../../../../tests/bundles.rs) first failed to import `packages::bundle`. A second red test caught the ambiguous checksum diagnostic. All ten now pass. Flipping one bit at every byte offset in turn, omitting Base, changing names, inserting parent paths, replacing a file with a link and exceeding limits all fail. A prior project still yields 20. Nested private sources from two roots with identical relative names survive the trip.
- [x] Scratch checks accepted 512-byte paths and rejected 513. Packing 63 full-size manifests with equally large sources used 8,281,258 bytes. A 64th exceeded 8 MiB. A 127-root case with 31 modules each worked, and 128 roots exceeded 4,096 entries. Failed packs left no new output. A 500-byte Linux file size limit forced the example's write cleanup.
- [x] A temporary `wasm32-unknown-unknown` harness imported the two bundles and ran their assembled callers under Node with no Wasm imports. The results were 20 and 4. A rehashed caller using 5 yielded 25 under the original lock. A one-byte edit to Base failed before execution. Ran [Lesson 95](../../../../docs/learning/phase-19.md#95--what-travels-with-a-locked-project) and checked [T53 through W53](../../../../docs/learning/checks.md#offline-bundles) against the working and damaged examples.

## CI Evidence Notes

Local verification through `26427d0` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings` and `cargo test --workspace --locked --no-fail-fast` (277). Release compiler and example builds, `node tests/perf/perf.test.mjs` (7), `python3 tests/installer.py -v` (4), offline `python3 dist/package.py`, the browser Wasm build and `wasm32-wasip1` library check passed. The existing `python3 tests/browser.py` suite passed 144 offline checks with emulated touch. The bundle API was tested separately from the browser UI. No hosted run for this advance.

## Changes Made

The review score exceeds 60 across the public API, negative tests and teaching material. Review these groups separately. The test fixture uses the running thread name for temporary directories. No new concurrency mechanism is involved.

1. `8c6ffd3` opened the advance. `956a5b8` separated the [source reader](../../../../src/packages/mod.rs) from validation and exposed internal [selection](../../../../src/packages/resolution.rs) and [lock verification](../../../../src/packages/lockfile.rs) to both input paths. All 267 prior tests passed.
2. `8c53cd7` specified the API. `708fbf0` added [in-memory bundles](../../../../src/packages/bundle.rs) and the [pack and inspect example](../../../../examples/bundle.rs). `b2ae7aa` separated diagnostics and `79e0fb7` checked the exact encoding independently.
3. `3957885` added the format, lesson and exercises. `26427d0` records [five CFUNotes](../../../evidence/ADV-PACKAGES-003.json). The [CLI and terminal](ADV-CORE-012.md) and [playground](ADV-WEB-019.md) remain separate advances.

## Check for Understanding

1. Follow [Combined](../../../../examples/library/combined.kf) through `4 dup Double::scale swap Triple::scale +`. Why does one copy of Base suffice for both calls? Why can the caller still fail to import Base?
2. Suppose a comment in `main.kf` contains a line beginning with `file `. Where does the [reader](../../../../src/packages/bundle.rs) find the next header? Why would counting characters give the wrong offset for `茶`?
3. In the [damage tests](../../../../tests/bundles.rs), what distinguishes an omitted Base, a one-byte edit and a rehashed edit? How would you repair each while keeping your trusted lock?
4. Two sets of 64 files each use 64 KiB per file. At what point does [export](../../../../src/packages/bundle.rs) reject this project? What other limits might reject a project with thousands of tiny modules?
5. Walk from the [lock pins](../../../../src/packages/lockfile.rs) to [selection](../../../../src/packages/resolution.rs) and project assembly on a Wasm host with no filesystem. Why does changing the caller to `5 combined` and updating its checksum still pass? What would you trust before running it?
6. In the [example](../../../../examples/bundle.rs), how would you force a write failure after successful verification? Compare the files left behind with an import failure while another project is active.
