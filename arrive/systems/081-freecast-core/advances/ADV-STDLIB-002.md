---
advance:
  id: "ADV-STDLIB-002"
  title: "Add UTF-8 text and checked byte-buffer helpers"
  system: "081-freecast-core"
  primary_component: "stdlib"
  components: ["stdlib", "checker", "runtime", "backend", "core", "packages", "web", "hosts"]
  started_at: "2026-12-19T13:09:07Z"
  implementation_completed_at: 2026-12-20T10:04:13Z
  review_time_estimate_minutes: 148
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 82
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

[Phase 18](../../../../docs/roadmap.md#phase-18) · [Design reference](../../../../docs/tech-direction/storage.md) · Follows [ADV-STDLIB-001](ADV-STDLIB-001.md)

Provide common text and byte operations with explicit units, loan duration and ownership costs.

## Behavioral Change

A caller can inspect UTF-8 byte counts and copy a bounded range without accidentally splitting a character or losing the source.

All offsets and counts are in bytes. `Text::prefix ( String i32 -- PrefixResult )` keeps the original and copies a valid prefix. `Bytes::copy-range ( Buffer Buffer i32 i32 i32 -- CopyResult )` takes source, destination, their respective offsets and count. Both ranges must fit before writing. At length, only a zero count fits. Failures discard the attempt. A nonempty transfer pays for the bytes copied and any first write to shared snapshot storage.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Specify text-prefix and buffer-range effects, empty ranges and failure behavior. Separate byte offsets from Unicode boundaries and document allocations.
- [x] Implement shared algorithms in kforth. Add only the checked primitives required for byte access and text construction, with equivalent interpreter and compiler paths.

## Bug Fixes

No existing defect. This adds two optional [standard modules](../../../../docs/tech-direction/standard-library.md#text-and-bytes).

## Risk + Rollback

`bcopy` and `utf8-prefix` become reserved primitive names. Programs defining either name must rename it. Both ranges must pass before paying for a copy or touching saved bytes. Remove the new modules and their host selectors together with both primitive implementations if recovery fails. Existing named buffer layouts and the serialized source format are unchanged.

## Evidence

- [x] [Range tests](../../../../tests/ranges.rs) cover empty and whole prefixes, signed extremes, two-, three- and four-byte scalars and independent edits. `"é!"` gives `"é"` at two bytes and fails at one. Both Wasm backends matched independent CRC-32 checks of valid prefixes of `"Aé🙂!"` and of the source after a prefix edit.
- [x] [Storage tests](../../../../src/runtime/storage.rs) checked allocation identity, byte zero and work before rollback. [Host tests](../../../../tests/hosts.py) checked exact ends, overruns, work limits, worker errors and saved bytes after traps. [Loan tests](../../../../tests/ranges.rs) rejected conflicting references on either stack.
- [x] The initial tests failed on missing modules, unknown `bcopy` and a missing Bytes attachment. All passed after implementation. Separate tidy commits prepared the copy paths and editor picker.

## CI Evidence Notes

Local checks through `4ed5944` passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked` (228), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (7), `python3 tests/installer.py -v` (4) and an offline `python3 dist/package.py` kit build.

`python3 tests/hosts.py` passed 62 programs, 20 rejections and one UI exclusion, including 166 browser runs. Both Wasm paths ran the 19 stateful probes on two instances. Native and WASI returned 2 for [the example](../../../../examples/ranges.kf) and 230 for [the stateful fixture](../../../../tests/fixtures/range-work.kf). `python3 tests/browser.py` passed 134 checks. Standalone downloads at widths 320 and 1280 matched the 1,367-byte CLI build. Touch was emulated. No remote CI run was requested.

## Changes Made

The aggregate review score is above 60. Review the following separate changes in order. The checker, interpreter and both emitters share exhaustive operations and must build together.

1. `56e9a99` prepared snapshot writes and string lengths. `07217ed` specified the new behavior. `a855cbb` implemented the [Text](../../../../stdlib/text.kf) and [Bytes](../../../../stdlib/bytes.kf) records and words, both primitives and host selection. The first review segment scored 52.
2. `7b20add` prepared a shared picker and moved the [existing annotation](../../../evidence/ADV-STDLIB-001.json). `a5ff7b8` added the browser checks. `3240bd3` covered the exact text budget and preflight. `4ed5944` shipped the example and modules in both playgrounds and the kit.
3. `427c5ec` documented [range and allocation rules](../../../../docs/tech-direction/storage.md#checked-ranges). `2a83570` added [Lesson 89](../../../../docs/learning/phase-18.md#89--when-is-one-byte-too-few) and four practice prompts with verified controls. [Five CFUNotes](../../../evidence/ADV-STDLIB-002.json) record the experiments. Next is [ADV-STDLIB-003](ADV-STDLIB-003.md).

## Check for Understanding

1. Predict `.s` after `"é!" string & len` and a separate failed `drop 1 prefix`. How can a combining accent complicate the stack comparison in `tests/ranges.rs`?
2. Trace `>r & r> utf8-prefix PrefixResult` in `stdlib/text.kf`. Which owners survive `PrefixResult.part` and which survive `PrefixResult.*`?
3. In `src/backend/direct/strings.rs`, why does a cut at length skip the byte load? What happens if the original ends at the last byte of a Wasm page?
4. Follow the two references in `src/runtime/mod.rs` from checked loan IDs to Rust buffer slots. What would go wrong if one buffer supplied both loans?
5. In `stdlib/bytes.kf`, how does `slice` arrange the two offsets? What work would a byte-at-a-time kforth loop add for a 1 MiB transfer?
6. A transfer from offset 1 of a three-byte source into offset 0 of a two-byte destination succeeds for count 2. Change the count to 3 and then to 2147483647. Explain why neither attempt can partially write or overflow the end calculation in either backend.
