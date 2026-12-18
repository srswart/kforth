---
advance:
  id: "ADV-CHECKER-015"
  title: "Check generic words against concrete stack types"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "backend", "runtime", "repl", "web", "hosts", "core"]
  started_at: "2026-12-18T15:52:42.017335220+00:00"
  implementation_completed_at: 2026-12-18T16:39:08.669917116Z
  review_time_estimate_minutes: 165
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 90
  risk_flags: ["public_api"]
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

[Phase 11](../../../../docs/roadmap.md#phase-11) · [Ownership model](../../../../docs/solution-intent.md#how-the-stack-enforces-ownership) · Follows [ADV-CHECKER-014](ADV-CHECKER-014.md)

Let one word describe a stack effect using a type parameter while preserving the caller’s ownership rules.

## Behavioral Change

A generic identity word can return the input integer or move a record back to the caller. A body that duplicates its input needs a copyable type.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CHECKER-015.
- [x] Define how type parameters bind to inputs and results. Resolve each call against its concrete types and report incompatible bindings at the call.
- [x] Check the body for each supported instantiation. Preserve ownership across calls and bound specialization work. Show the chosen effect in both REPLs.
- [x] Demonstrate a single definition used at two types in the playground and extend the learning exercises.

## Bug Fixes

Excessive nesting across generic calls and control blocks could exhaust the checker stack. Both now share one depth limit and report the source position that exceeds it.

## Risk + Rollback

Reusing the integer body for a noncopyable record could hide an illegal copy. Disable reuse if a cold check and a cached check disagree.

## Evidence

- [x] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [x] Call the same identity word on an integer and a record with an owned string. Preserve the caller’s stack prefix and read the returned text on all five paths.
- [x] Try a generic body using `dup drop` with both types in both orders. Reject the noncopyable case and keep earlier definitions usable.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- On `work`, f674239 required private instances before the checker supported them. In 5d4c1d9 all six initial generic tests passed after correcting a temporary lifetime in the test and a reserved helper name. The browser tests in dd9ac8f preceded the editor example in b126448.
- Review the [checker](../../../../src/checker/generic.rs), [regression tests](../../../../tests/generics.rs), [playground](../../../../web/editor.js), documentation and evidence separately. The indirect staging and second-input probes in 8b76324 exercise two paths that integer identity alone misses.
- The combined nesting test in b62f21a failed before 6d77af4. The shared depth check now rejects excessive nesting on a 2 MiB debug stack. The offline Wasm REPL kept the old stack and successfully ran the next command at widths of 320, 390 and 1280 pixels.
- [The generic example](../../../../examples/generics.kf) gives 42 on native, WASI, compiled browser Wasm, the terminal and browser REPLs. The compiled Wasm exports gave 42, 0, 5 and 11 with no imports. The ownership rejection passes in both call orders. A nested image, string and buffer probe gave 269 in the terminal and native build.
- Local verification passed 176 workspace tests in each of debug and release, formatting, Clippy with warnings denied, 114 host checks and 80 browser checks. The playground engine is 456,562 bytes. Phone layouts were tested using Chromium emulation.
- Ran [lessons 41–44](../../../../docs/learning/phase-11.md), the eight Phase 11 exercises and their counterexamples. The [four generic CFUNotes](../../../evidence/ADV-CHECKER-015.json) refer to questions 2–5.

## Check for Understanding

1. Trace `37 measure` in `examples/generics.kf`. Where does the integer wait while the label moves, and why does measuring four letters add five?
2. For `generic: first ( T U -- T ) drop ;` compare `2 3 first` with `2 "s" string first`. Which inputs must the reuse test in `src/checker/generic.rs` compare? Why would a result type alone be insufficient?
3. In `tests/generics.rs` why would renaming `probe-depth` to `height` fail before any call? After restoring the name, what does `9 1 count` leave and how does the hidden depth reach the inner word?
4. Why must `src/checker/stage.rs` reject `[ 1 wrap ] constant bad` if `wrap` calls generic `keep`? Which dictionary entries exist when validation reaches the inner call?
5. How do 30 nested conditionals inside a new `outer` specialization calling a new `inner` fit the checker budget? Predict the result with 31 conditionals, then design a loop variant that confirms the same rule and tests rollback.
