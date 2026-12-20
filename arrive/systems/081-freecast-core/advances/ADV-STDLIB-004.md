---
advance:
  id: "ADV-STDLIB-004"
  title: "Provide deterministic string-keyed maps"
  system: "081-freecast-core"
  primary_component: "stdlib"
  components: ["stdlib", "checker", "runtime", "backend", "core", "syntax", "repl", "packages", "web", "hosts"]
  started_at: "2026-12-19T13:09:07Z"
  implementation_completed_at: 2026-12-20T11:34:43Z
  review_time_estimate_minutes: 170
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 97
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

[Phase 18](../../../../docs/roadmap.md#phase-18) · [Design reference](../../../../docs/tech-direction/standard-library.md#ordered-maps) · Follows [ADV-STDLIB-003](ADV-STDLIB-003.md), [ADV-STDLIB-002](ADV-STDLIB-002.md)

Support bounded lookup, insertion, replacement and removal while preserving one owner for each stored value.

## Behavioral Change

Programs can distinguish a missing key from a stored zero and observe a documented order when iterating.

`map: Scores i32 ;` declares a bounded, insertion-ordered sequence of private entries. `Scores.put` consumes an owned key and value, replaces in place or appends. `has?` distinguishes a miss from zero. `get` can only copy a copyable value. `remove` moves any supported value out. Missing reads or removals fail. `key-at` copies a key for iteration. Shared and exclusive operations end their input loans.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Specify exact UTF-8 key equality, insertion order, replacement policy and missing-key effects. Start with a sequence of checked entries and measure its work bound.
- [x] Implement the public words and any required resource accounting on all targets. Trace replacement and removal for values that contain owners.

## Bug Fixes

No existing defect. The [new regression tests](../../../../tests/maps.rs) cover lookup through the wrong loan, replacement at capacity, retained payloads and rollback. The editor test uses the export selector for the five-word example.

## Risk + Rollback

The [private entries](../../../../src/runtime/storage.rs) keep the first key on replacement. The direct emitter releases the duplicate key and the previous value's owned strings. Removal detaches the value and shifts the remaining entries toward the start, skipping the vacated slot during cleanup. No slot address can escape. [Work and retention limits](../../../../docs/tech-direction/storage.md#ordered-map-storage) bound cost. Rebuilding a long query can exhaust the existing text budget before map work on the REPL and direct Wasm. Ordinary Rust-backed exports retain their existing text policy.

To withdraw support, remove the [Maps module](../../../../stdlib/maps.kf) and host selectors alongside the keyed declaration, checker operations and both emitters. Keep the shared sequence method definitions. Maps have no serialized representation or host ABI to migrate.

## Evidence

- [x] [Ordered maps](../../../../examples/map-demo.kf) inserts A and B, replaces A in a full map, and returns length 2, first value 7, membership −1 for B at zero and 0 for missing C. [The fixture](../../../../tests/fixtures/map-work.kf) checks reinsertion, compaction, copyable pairs and a removed record whose two strings still give 24 after new allocations. The REPL also recovers a nested label after an attempted second removal.
- [x] Keys use exact UTF-8 bytes, including empty text, ASCII case and separate composed and decomposed spellings. Reject oversized keys, full insertion, missing reads and removals, illegal copies, mixed types and conflicting loans. At 22 work units per iteration, 2,978 scans pass, 2,979 fail and the next call succeeds. The empty-key replacement check detects a leak even when the entry count remains correct.
- [x] The parser initially rejected `map:` and the module was absent. Six failing tests went green after implementation. The editor regression first failed on the missing Maps attachment. A preparatory refactor shared checked effects with REPL help and passed all 236 existing Rust tests.

## CI Evidence Notes

Local verification through `2e6f4eb`. Passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (244), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (7), `python3 tests/installer.py -v` (4) and an offline `python3 dist/package.py` build.

`python3 tests/hosts.py` passed 66 programs, 20 rejections and one UI exclusion with 174 browser runs. After adding the empty-key check, reran both map programs on all four targets. Native and WASI returned 7 and 42. The two Wasm routes executed 5 example and 29 fixture calls on each of two instances. `python3 tests/browser.py` passed 140 checks. `python3 tests/compiler_browser.py` repeated all 66 CLI byte comparisons on synchronous and worker paths with the final fixture. Standalone downloads at widths 320 and 1280 matched the 2,555-byte CLI module. Touch was emulated. No hosted CI run was requested.

## Changes Made

The aggregate score exceeds 60 because the typed collection is shared between the parser, checker, interpreter, two emitters, hosts and course material. Review the changes in these groups.

1. `9d91a17` shares collection effects. `f7a523a` records the proposed behavior. `49047c1` and `719a5c0` specify the operations, errors and work boundaries.
2. `ffc95a9` adds checked declarations, REPL support, Rust generation and the opt-in library. `969ae36` adds [direct Wasm](../../../../src/backend/direct/sequences/maps.rs). `58cf53b` tests key boundaries and independent copies.
3. `21b7c14` and `26386c3` cover installation and offline interaction. `c6a2aa1` checks descriptor reuse. `f087011` tests text and map budgets independently.
4. `8d0db1b` documents the contracts. `8117b17` adds [Lesson 91](../../../../docs/learning/phase-18.md#91--is-zero-a-missing-key) and four verified practice prompts. `2e6f4eb` records [five CFUNotes](../../../evidence/ADV-STDLIB-004.json). Next is [ADV-STDLIB-005](ADV-STDLIB-005.md).

## Check for Understanding

1. In [the demo](../../../../examples/map-demo.kf), predict `first-score`, `count`, `has-zero` and `missing` after A is replaced. How would you call each in the offline editor, and why would testing B with `get 0<>` be wrong?
2. Try implementing the search with a sequence of records holding a `String` key. Why do `at` and `=` fail? What can [the private lookup](../../../../src/runtime/storage.rs) do without lending an entry to the caller?
3. Repair `1 StringMap &mut "k" string "ok" string StringMap.put & "k" string StringMap.get`. Predict the result of a second removal. Which part fails in [the checker](../../../../src/checker/records.rs) and which at runtime?
4. Trace replacing a nested label in a full map. Which key and which strings must [direct Wasm](../../../../src/backend/direct/sequences/maps.rs) release? What would you measure if the entry count stayed correct during thousands of empty replacements?
5. Remove A from [A, B, C, D]. Trace the next three slots. How could a backwards copy pass the two-entry test but fail `shift-many` in [the fixture](../../../../tests/fixtures/map-work.kf)?
6. A one-entry integer map costs five units to create and populate. How many `has?` calls fit for 64 and 65 query bytes? Does an early mismatch change the charge? Which [other budget](../../../../docs/tech-direction/storage.md#ordered-map-storage) can intervene for a 1,024-byte query?
