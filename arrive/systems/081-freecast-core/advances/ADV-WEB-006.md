---
advance:
  id: "ADV-WEB-006"
  title: "Verify and teach Phase 6B across all five execution paths"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "hosts", "core"]
  started_at: "2026-12-18T04:53:51.871724991+00:00"
  implementation_completed_at: 2026-12-18T05:10:37.104383793Z
  review_time_estimate_minutes: 110
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 56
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

Run arithmetic programs across the compiler targets and REPLs and teach the edge cases. See the [Phase 6B contract](../../../../docs/tech-direction/prototype-contract.md#phase-6b-integers-and-flags).

## Behavioral Change

The playground includes a numeric example and guidance. Versioned exercises and answers cover calculation, debugging and writing code.

## Planned Implementation Tasks

- [x] Confirm the feature branch for ADV-WEB-006.
- [x] Verify positive programs and runtime failures across hosts.
- [x] Publish the playground example and guide.
- [x] Check the worked examples and solutions against counterexamples.

## Bug Fixes

None recorded.

## Risk + Rollback

A total alone can hide invalid results. A browser that traps for another reason can hide a missing export.

Revert the starter and guide while retaining independently runnable arithmetic fixtures.

## Evidence

- [x] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [x] Check native, WASI, compiled browser Wasm, terminal, offline and touch operation.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Generalized the compiled failure checks and reran all 21 prior host cases. The browser test first failed on the missing Numbers and flags starter. A separate failing highlight check led to using the initial dictionary for syntax coloring.
- Added the timer example and release v0.4.1. Native, compiled browser Wasm, WASI and both REPLs returned 205255. All 30 compiled host checks and 28 browser checks passed, including isolated offline Chromium and a 390 px touch viewport. Physical phones remain untested.
- Rust passed 81 tests each in debug and release, formatting and strict Clippy. A temporary set of 68 additional numeric expressions agreed across all three compiled targets and the terminal.
- Ran 12 lessons, 24 practice answers and incorrect controls including four new code variants. Saved two observations in arrive/evidence/ADV-WEB-006.json. Local port 8999 served the final assets.

## Check for Understanding

- How could an editor show the right stack and still miss two built-ins? Trace `setBuiltins` in web/editor.js back to the initial Wasm reply.
- Which argument to `brightness` in tests/hosts.py exposes an upper endpoint one second too late? Why would the default timer miss it?
- Trace `125 timer` in examples/numbers.kf from `/mod` through `-rot`. Which operation packs the minutes into the hundreds place?
- What does a successful call after a Wasm trap prove in the divide-by fixture? How does tests/browser.py check the separate REPL rollback guarantee?
- In exercise W5, which probe exposes a narrow intermediate, and why does `3 4 percent` pass both versions?
