---
advance:
  id: "ADV-STDLIB-001"
  title: "Establish opt-in standard modules and numeric helpers"
  system: "081-freecast-core"
  primary_component: "stdlib"
  components: ["stdlib", "checker", "packages", "core", "web", "hosts"]
  started_at: "2026-12-19T13:09:07Z"
  implementation_completed_at: 2026-12-20T09:44:55Z
  review_time_estimate_minutes: 108
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 58
  risk_flags: []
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

[Phase 18](../../../../docs/roadmap.md#phase-18) · [Design reference](../../../../docs/tech-direction/standard-library.md) · Follows [ADV-HOSTS-013](ADV-HOSTS-013.md)

Grow the kforth-written library without silently changing the names visible to existing programs.

## Behavioral Change

Import a documented numeric module and call its public helpers. Existing code keeps `space`, `spaces` and its own local names.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Inventory primitive and reserved names. Define module selection, versioning and distribution for CLI, REPL and offline compiler alongside `src/checker/standard.kf`.
- [x] Write integer clamp and membership helpers in kforth under `stdlib/`. Specify operand order, inclusive endpoints, reversed limits and signed extremes with examples.

## Bug Fixes

No existing defect. This adds the first optional standard module.

## Risk + Rollback

Automatic imports could shadow existing words. Keep both selection and import explicit. To roll back, remove the bundled selector, browser option and example together. Projects can still supply the [module source](../../../../stdlib/numeric.kf) with `--lib`.

## Evidence

- [x] [Host cases](../../../../tests/hosts.py) returned 0, 5 and 10 for −2, 5 and 11 between 0 and 10. Both endpoints, reversed and equal bounds and signed extremes passed. [Library tests](../../../../tests/libraries.rs) compared 225 triples with Rust for both words.
- [x] A local `clamp` returned 42 while `Numeric::clamp` returned 10. Both calls and quotations of the private helper were rejected. The original [format example](../../../../examples/format.kf) returned 7 and printed `"A   B\nAB\n7 \n"` after reset.
- [x] After the separate tidy, the new CLI and terminal tests hit usage help, library tests lacked the file and the editor test failed at “missing Numeric attachment”. Reruns passed with the feature in place.

## CI Evidence Notes

Local checks on the implementation at `84f0705` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (222 tests), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (7), `python3 tests/installer.py -v` (4) and `python3 dist/package.py` with an output directory. The kit checked, compiled and interpreted the example.

`python3 tests/hosts.py` passed 60 programs, 20 rejections and one UI exclusion with 162 browser runs. Native and WASI printed 10. Both Wasm paths passed 12 calls per instance with two instances each. `python3 tests/browser.py` passed 131 checks. Offline downloads at widths 320 and 1280 matched the 265-byte CLI output. Node reran the saved module, solutions and incorrect variants. Touch was emulated. No remote CI run was requested.

## Changes Made

- `29ff4e8` tidied editor example selection and the terminal test helper. `7bf9d2c` added failing host tests and updated the [earlier editor note](../../../evidence/ADV-WEB-013.json) for its moved line.
- `84f0705` added [Numeric](../../../../stdlib/numeric.kf), [the caller](../../../../examples/clamp.kf), `--stdlib numeric`, the offline picker and kit sources. The primitive inventory is unchanged.
- `9af6db9` added the [contract and name inventory](../../../../docs/tech-direction/standard-library.md), [Lesson 88](../../../../docs/learning/phase-18.md) and four practice prompts with checked answers. [Five CFUNotes](../../../evidence/ADV-STDLIB-001.json) record implementation experiments.
- [ADV-STDLIB-002](ADV-STDLIB-002.md) follows with text and byte-buffer helpers.

## Check for Understanding

1. Trace `99 11 10 0 clamp` through both words in `stdlib/numeric.kf`. What is on each stack at `max` and after `min`?
2. Would `2dup - 0>` sort the same pairs as `2dup >`? Try the smallest and largest signed integers in that order with 0 as the candidate.
3. Could `1+ within` implement inclusive membership after sorting? Find an interval where the adjusted endpoints coincide. How does `in-range?` avoid the problem?
4. In `src/driver/mod.rs` and `src/libraries.rs`, trace the source chosen by `--stdlib numeric` and `--lib numeric`. Why does a qualified call still require `use: Numeric`?
5. In `web/editor.js`, attach a module declared as `nUMErIC` in `custom.kf`, then add Numeric. What can the button check and where is the collision reported?
6. Modify `examples/clamp.kf` to expose a new `percent` word in the browser. How can Run and Compile share the implementation? Which entry should stay private and which test in `tests/compile_editor.py` demonstrates this?
