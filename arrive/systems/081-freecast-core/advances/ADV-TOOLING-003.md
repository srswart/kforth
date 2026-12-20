---
advance:
  id: "ADV-TOOLING-003"
  title: "Expose stack effects, visible completions and definitions"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "checker", "packages", "syntax", "core", "repl"]
  started_at: "2026-12-19T13:11:00Z"
  implementation_completed_at: 2026-12-20T16:34:36Z
  review_time_estimate_minutes: 143
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 82
  risk_flags: [public_api, caching, concurrency]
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

[Phase 20](../../../../docs/roadmap.md#phase-20) · [Design reference](../../../../docs/tech-direction/language-server.md) · Follows [ADV-TOOLING-002](ADV-TOOLING-002.md)

Teach users what a word consumes, who owns the result and which definition a call reaches.

## Behavioral Change

Hover displays the resolved stack effect and ownership constraints. Completion respects visibility and definition lookup follows module qualifications.

Trace two calls spelled `scale` and two spelled `keep`. Check whether the same short spelling implies the same destination, whether the same destination implies the same effect, and what a caller can know before a whole file checks.

## Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [x] Expose resolved identities and scope snapshots from the checker. Distinguish built-ins, imports, concrete generic calls and generated words with multiple origins.
- [x] Serve hover, completion and go-to-definition using the current revision. Report ambiguity and incomplete input honestly. Cover shadowed and inaccessible names.

## Bug Fixes

A duplicate declaration could redirect an earlier call during error recovery. Navigation now requires a valid dictionary. Return-stack reads distinguish saved operands from data-stack inputs. A buffer awaiting a full replacement rejects navigation. A dangling qualifier can receive edits at either colon while the original diagnostic remains visible.

## Risk + Rollback

An incorrect destination can look plausible when the signature and relative coordinates agree. The [index](../../../../src/checker/navigation.rs) uses lexical scope at the source site and checked identities when available. The [workspace](../../../../src/tooling/navigation.rs) compares results across callers and uses each revision’s own file map. Unresolved targets yield no jump. A body error can leave a declaration without a specialization. Recovery is limited to a dangling qualifier and a missing final `;`. The index adds per-revision memory and work. No editor latency budget was measured.

To withdraw the protocol feature, remove the three capabilities, navigation request variants and handlers together. Keep push and pull diagnostics. Revert the index and snapshot API as a separate group if necessary. Neither source syntax nor runtime storage changed.

## Evidence

- [x] The preparatory refactor passed all 308 existing tests. `cargo test --locked --test navigation` first failed on missing Snapshot methods. `cargo test --locked --test lsp navigate_both` then failed on the absent hover capability. The passing rerun covers both modes over real pipes.
- [x] The [navigation client](../../../../examples/navigation.py) follows `Double::scale` and `Triple::scale` in [combined.kf](../../../../examples/library/combined.kf) to `double.kf` and `triple.kf` at the same range. Both hovers show `i32 -- i32`. The same `keep` declaration yields `i32` and owned `Label` calls. `len` takes a shared borrow.
- [x] The [workspace tests](../../../../tests/navigation.rs) exclude private `factor` outside its module, preserve an earlier binding across a local shadow and offer qualified alternatives for ambiguous names. A generated name has two origins. A shared input can have conflicting destinations. Changed pins suppress navigation.
- [x] The additional failing cases covered a duplicate, saved input on `r@` and an invalidated buffer. The final trigger test failed with zero choices at `Double:`. It now offers the one public word at either colon and retains later source offsets.
- [x] [Lesson 100](../../../../docs/learning/phase-20.md#100--which-word-did-i-call) and exercises T58, D58, R58 and W58 were checked against successful and incorrect examples. All five [CFUNotes](../../../evidence/ADV-TOOLING-003.json) were imported and their anchors verified.

## CI Evidence Notes

Local verification through `fee0b5a` ran `cargo fmt --all --check`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (322 passed), `cargo build --release --locked`, `node tests/perf/perf.test.mjs` (7 passed) and `python3 tests/installer.py -v` (4 passed). Built the release `inspect_package` example and `kforth_web` for `wasm32-unknown-unknown`. Checked the library for `wasm32-wasip1`. Ran the workspace example and both Python clients with the offline installation and an empty PATH for the clients. Repeated `cargo test --locked --test lsp --test navigation` 20 times. No hosted CI run or live editor session is claimed.

## Changes Made

The combined review score exceeds 60. Review the separate commit groups in order.

1. `ef63029` opens the advance. `ee8bc38` isolates shared primitive descriptions and cached caller lookup.
2. `c5a711a` specifies the workspace behavior. `00396c8` retains bindings, checked effects and source origins.
3. `be77b82` adds pipe and cancellation tests. `97e8a55` connects the protocol. `75dbe6c` and `fa0dd19` cover the first failure cases.
4. `bb99a30` checks multiple contexts and encodings. `0ba8323` supplies a runnable client. `d070890` and `ae8fcbc` add the lesson and observations.
5. `fc3c5ee` and `fee0b5a` cover completion before the first letter of a qualified word.

## Check for Understanding

1. Trace `4 dup Double::scale swap Triple::scale +` in [combined.kf](../../../../examples/library/combined.kf). Which part of each definition result distinguishes the two targets when their ranges and stack effects agree?
2. In [generics.kf](../../../../examples/generics.kf), why do two calls to `keep` need different ownership explanations? Trace a call index through [the linked dictionary](../../../../src/checker/navigation.rs) to its source declaration. Which value does `len` consume?
3. A library exports `scale`. A local `scale` appears after a call, then a second local `SCALE` is added. Which target should the first call have before the duplicate? What can the [declaration index](../../../../src/checker/navigation.rs) safely report after it?
4. Compare [`add-two`](../../../../tests/fixtures/generated.kf) and [`finish!`](../../../../tests/fixtures/recipe.kf). Which two source locations explain the generated name? Why could following the last instruction of an inlined compiler word produce a misleading hover?
5. In the [client](../../../../examples/navigation.py), what UTF-16 edit completes `Double::sc` after the crab? How does that range change in UTF-8? What other edits repair the data stack?
6. A hover shares a [worker](../../../../src/tooling/lsp/mod.rs) with a pending push. Which messages should survive cancellation of the hover? How does the answer change if a newer document version arrives first?
