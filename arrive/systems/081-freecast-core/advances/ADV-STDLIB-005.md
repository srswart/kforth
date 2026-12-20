---
advance:
  id: "ADV-STDLIB-005"
  title: "Publish collection algorithms and cross-host examples"
  system: "081-freecast-core"
  primary_component: "stdlib"
  components: ["stdlib", "hosts", "web", "packages"]
  started_at: "2026-12-19T13:09:07Z"
  implementation_completed_at: 2026-12-20T12:07:42Z
  review_time_estimate_minutes: 105
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 57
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

[Phase 18](../../../../docs/roadmap.md#phase-18) · [Design reference](../../../../docs/tech-direction/standard-library.md#collection-algorithms) · Follows [ADV-STDLIB-004](ADV-STDLIB-004.md)

Demonstrate composition of standard words with user-defined code and teach the costs of moves, loans and iteration.

## Behavioral Change

A learner can reduce a sequence and build a frequency table in ordinary kforth, then reuse both examples in the playground.

`Sequences::each-int` and `Sequences::fold-ints` accept checked quotation slots. The first returns the input owner. The second returns the accumulator. `sum` uses the fold. The frequency example combines `reverse-strings` with `Maps::tally` to count owned tokens in first-seen order.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Add documented traversal and reduction words with checked callback effects. Provide a numeric sum and a word-frequency program under `examples/` with explicit imports.
- [x] Exercise both programs through the terminal, browser REPL, native, WASI and both browser Wasm compilers. Add lessons and versioned practice cases with independent answers.

## Bug Fixes

The first full host run reached its final coverage check and failed because the command probes reused the variable holding the browser inventory. `ef73b15` separates each expected result from that set. The omission control and final inventory comparison both pass on the rerun.

## Risk + Rollback

Callbacks receive integer copies. A loan saved by the caller prevents moving the collection into the loop. A callback can change a cell or print, so the [failure fixture](../../../../tests/fixtures/algorithm-work.kf) checks the previous value and output after a trap.

Reversing owned strings takes a second reservation. A tally copies its key for one or two queries. Distinct keys require repeated scans. The [work calculation](../../../../docs/tech-direction/standard-library.md#how-much-work-fits) gives a reproducible bound for short keys. The example expects tokens supplied by the caller.

To withdraw these additions, remove the five helpers and their private fold specialization, callers and playground and kit entries together. Keep the existing sequence and map operations. The compiler, runtime and host ABI are unchanged.

## Evidence

- [x] [Sequence sum](../../../../examples/sequence-sum.kf) gives 8, empty gives 0 and the ordered fold gives 368. [Word frequency](../../../../examples/word-frequency.kf) returns 2 for café, 1 for 茶 and 2 at the first key. The terminal and browser REPLs, native, WASI and both Wasm backends agree. The command probes substitute a small `main` to call the other exports.
- [x] [Six Rust tests](../../../../tests/algorithms.rs) cover effects, a typed token that needs the owner, an outstanding loan, empty collections, exact bytes, full maps and recovery. A later division by zero restores the original sequence, saved variable and output. In the REPL and both Wasm backends, 1,024 identical short tokens fit. For fresh distinct short keys 179 fit, 180 fail and the next call succeeds.
- [x] `08251fe` extracted shared editor checks first. The existing 11 checks passed. The first five new Rust tests failed on absent words or templates and passed after the kforth changes. The new editor test failed on the missing example and passed once both projects were bundled.

## CI Evidence Notes

Local verification through `3a69f91`. Passed `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (250), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (7), `python3 tests/installer.py -v` (4) and offline packaging with `python3 dist/package.py`.

`python3 tests/hosts.py` passed 69 programs, 20 rejections and one UI exclusion across 180 browser runs. Both Wasm backends ran ten fixture calls on each of two instances. `python3 tests/browser.py` passed 144 checks, including 69 CLI byte comparisons on both synchronous and worker paths. Standalone downloads for the sum (2,067 bytes) and frequency (3,252 bytes) matched the direct CLI builds at widths 320 and 1280. Touch was emulated. No hosted CI run was requested.

## Changes Made

1. `ae185f9` records the plan. `fe82276` specifies the examples and checks. `a97dd3b` tests an owner-taking callback and the work limit.
2. `0282c4f` implements [traversal and folding](../../../../stdlib/sequences.kf) and [counting](../../../../stdlib/maps.kf) in kforth. `cffabb0` adds the examples to the editor and installer.
3. `fd9ed8f` explains the effects and costs. `9b448d3` adds [Lesson 92](../../../../docs/learning/phase-18.md#92--what-can-the-callback-see) and [four checked exercises](../../../../docs/learning/checks.md#collection-algorithms). `e2de22c` preserves [five CFUNotes](../../../evidence/ADV-STDLIB-005.json). `3a69f91` reanchors the [previous editor observation](../../../evidence/ADV-STDLIB-004.json).
4. This completes [Phase 18](../../../../docs/roadmap.md#phase-18). Next is [ADV-PACKAGES-001](ADV-PACKAGES-001.md).

## Check for Understanding

1. In [sequence-sum.kf](../../../../examples/sequence-sum.kf), trace `total` and `order` after each reading. Why does swapping the two arguments before `splice step` change only one result? What does `' step execute` tell the checker?
2. In [sequences.kf](../../../../stdlib/sequences.kf), which stack holds the owner and index when the fold calls its step? Why would `r>` or a call that needs `Ints` fail inside the quotation? Show how to append after a visit.
3. In [the frequency test](../../../../tests/algorithms.rs), which check catches an omitted Sequences library? How would you distinguish this failure from a trap halfway through [a visit](../../../../tests/fixtures/algorithm-work.kf) using the saved cell and output?
4. Remove `reverse-strings` from [word-frequency.kf](../../../../examples/word-frequency.kf). Which export changes? Construct a three-token input for which all three answers conceal the reversal.
5. Trace the key copies on a hit and a miss in [tally](../../../../stdlib/maps.kf). What happens to key zero after a, b, a if the update removes and reinserts a? How would you preserve the original token for another use?
6. In the [work test](../../../../tests/algorithms.rs), derive the charge for 179 distinct short keys and compare it with 1,024 repetitions of one short key. How does padding each distinct key to 65 bytes change the largest input that fits?
