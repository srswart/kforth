---
advance:
  id: "ADV-BINDINGS-004"
  title: "Supply portable implementations of reviewed crate bindings"
  system: "081-freecast-core"
  primary_component: "bindings"
  components: ["bindings", "backend", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: 2026-12-19T22:42:09Z
  review_time_estimate_minutes: 110
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 61
  risk_flags: []
  evidence: [tidy:preparatory, tdd:red-green, tests:integration, tests:e2e, docs:updated]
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

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/rust-bindings.md) · Follows [ADV-BACKEND-012](ADV-BACKEND-012.md)

Make approved checksum and image operations available without running Cargo during direct builds.

## Behavioral Change

An offline direct build can execute the reviewed bindings while keeping the compiled browser interface self-contained.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Inventory `src/bindings` and compare checked effects, limits and errors. Document how audited helper code is built, versioned, licensed and included only when referenced.
- [x] Link or lower the reviewed operations and test byte representation, image ownership and failure cleanup. Fail explicitly on an unknown binding.

## Bug Fixes

The direct compiler previously rejected image types and checksum operations. The source checker and the default Rust target retain their existing behavior.

## Risk + Rollback

A helper update could drift from its Rust source. Pin provenance and disable that binding until reference fixtures agree again.

## Evidence

- [x] Match `ascii() = -873187034`, `empty() = 0`, the UTF-8 checksum and `image_probe() = 178`. Verify a direct build without Cargo or network access.
- [x] Check an invalid pixel access, a subsequent clean call and an unapproved binding. Inspect module imports and verify integer-only artifacts omit helpers.
- [x] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Local verification of the implementation through `ff79bd2` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (213 tests), `cargo build --release --locked` and `node tests/perf/perf.test.mjs` (2 checks). Both runs of `python3 tests/hosts.py` passed 241 checks. `python3 tests/browser.py` passed 104. All 44 prior direct programs retained byte-identical binaries. See the [CI workflow](../../../../.github/workflows/kforth.yml). There is no remote run for these local commits.

With an empty `PATH`, an empty Cargo home and `CARGO_NET_OFFLINE=true` the release compiler built eight programs for `wasm-direct`. In Node 24, each Wasm route passed 774 calls across two instances of each program with no host imports. [Checksum](../../../../examples/checksum.kf) returned −873187034, 0, 235179326 and 9 for `ascii`, `empty`, `accent` and `reuse`. [Image](../../../../examples/image.kf) returned 178. For [read-pixel](../../../../tests/fixtures/binding-work.kf) the triples (result, output bytes, saved value) were (255, 1, 127), (trap, 0, 127) and (0, 1, 0). The extra 12 direct traps were expected at the image and text work limits. The direct clone stress test stabilized at 257 pages, the Rust build at 23. Both reused memory on subsequent calls.

## Changes Made

- `e762859` separated dependency selection, shared image constants and lazy arena reservations. All 212 previous Rust tests passed. In `147f47d` two [direct compiler tests](../../../../tests/direct.rs) failed on `crc32` and building the image example separately failed on `Image`.
- `731b48d` lowered [the seven registered operations](../../../../src/backend/direct/bindings.rs) and image cloning. All five direct tests passed, including unknown words, loan errors, integer `invert` and omission of unused helpers. The [design reference](../../../../docs/tech-direction/rust-bindings.md) covers pinned parameters, licensing and per-call limits.
- `ff79bd2` added full RGBA and reuse checks in [the host suite](../../../../tests/hosts.py). Returning the source from clone in an isolated build changed [independent](../../../../tests/fixtures/direct-bindings.kf) from 255178 to 178178, while `image_probe` still gave 178. See [five further experiments](../../../evidence/ADV-BINDINGS-004.json).
- `05074c7` adds [Lesson 78](../../../../docs/learning/phase-16.md#78--what-crosses-the-binding-boundary). T36 through W36 include a stack trace, diagnosis, repair and new word. Both Wasm builds returned 149, 29, trap, trap and 77 for W36. Swapping coordinates reversed only the first two results.
- The combined review score is 61. Review the preparatory change and failing tests through `147f47d` first, then the emitter in `731b48d`, the stronger checks in `ff79bd2` and finally the teaching and evidence changes. Keep the shared registry selection and both operation families in the same advance so each accepted binding has a working implementation with the same ownership and rollback checks.

## Check for Understanding

1. In `direct-bindings.kf` trace the bytes after `append` and `push` in `composed`. Which descriptor field controls the checksum loop? How could a wrong load still pass all four exports of `examples/checksum.kf`?
2. Which bits of `CBF43926` change when `ascii` returns a negative cell? How would you audit an additional Rust crate before adding a direct helper, and which module inspections would catch a leaked import or an unused helper?
3. In `filter`, what should the first four bytes be after grayscale and inversion? Why might `image_probe` and `independent` both pass with an invisible image?
4. After `read-pixel(128,127)`, what should a call at (256,0) publish and commit? Which valid pixel could it accidentally read, and why would a Wasm memory check miss that error?
5. In `red`, which coordinate is multiplied by 256? Predict the two off-diagonal W36 results if you reverse the arguments. Would a check at the origin detect the mistake?
6. Why does `copies(63)` fit the direct budget while `copies(64)` traps even with `drop` in the loop? Predict the saved value after both calls and explain why the next small call can reuse memory.
