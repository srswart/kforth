---
advance:
  id: "ADV-WEB-011"
  title: "Teach and verify compile-time programming on five paths"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "hosts", "repl", "core"]
  started_at: "2026-12-18T14:58:22.450992285+00:00"
  implementation_completed_at: 2026-12-18T15:15:36.207561513Z
  review_time_estimate_minutes: 106
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 52
  risk_flags: []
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

[Phase 10](../../../../docs/roadmap.md#phase-10) · [Design proposal](../../../../docs/tech-direction/compile-time-programming.md) · Depends on [ADV-CHECKER-013](ADV-CHECKER-013.md)

Make the new syntax inspectable and runnable in the browser and terminal.

## Behavioral Change

A portable example combines staged values, captured code and compiler words.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-WEB-011.
- [x] Add an editor example and help. Verify mobile and offline use, typed diagnostics and rollback.
- [x] Extend both host suites, roadmap, contracts, learning materials and public exercises.

## Bug Fixes

None recorded.

## Risk + Rollback

Matching engines can share a checker defect. Withhold the example if independent answers disagree.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Compare independently calculated results in native, WASI, browser Wasm and both REPLs.
- [x] Exercise a broken specialization, verify recovery and test the offline touch layout.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- On `work`, 02f783d failed because `words` omitted the compiler label. After fa70746 all 13 metaprogramming tests passed. Verified formatting, Clippy with warnings denied and 162 Rust tests each in debug and release.
- All 108 host checks and 74 browser checks passed. Native, WASI, browser Wasm and both REPLs agreed. The compiled example returned 42. Interactive Wasm measured 390,841 bytes. Checked the offline playground at 1280, 390 and 320 pixels in Chromium.
- Verified six guide examples, [lessons 37–40](../../../../docs/learning/phase-10.md) and the eight new practice answers and counterexamples. Saved [the two inspection observations](../../../evidence/ADV-WEB-011.json).

## Check for Understanding

1. With `examples/metaprogramming.kf` loaded, how does `4 lift` produce 48? Which values could you change during an interactive call without another `make`?
2. What should `see n` return after `( prefix ) [ 6 7 * ] constant n`? How does `Origin::Computed` preserve the older output for `7 constant bonus` in `tests/storage.rs`?
3. Trace `see compiler:` through `src/syntax/mod.rs`. Why would adding an entry to the help table alone still leave an error at column five?
4. In `tests/metaprogramming.rs` the caller saves `1 ' lift` and tries a quotation containing only `drop`. Where should the error point and what should `execute` leave on the existing stack?
5. Suppose the affine example gives 5 at input 1 on all five paths. Which pair of capture lists could still be reversed? Choose another input and predict both results before comparing the engines.
