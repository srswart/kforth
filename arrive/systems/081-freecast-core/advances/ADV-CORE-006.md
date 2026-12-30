---
advance:
  id: "ADV-CORE-006"
  title: "Load and teach a portable standard library written in kforth"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "syntax", "checker", "backend", "runtime", "repl", "web", "hosts"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T11:11:40.916911866Z
  review_time_estimate_minutes: 147
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 78
  risk_flags: [concurrency, public_api]
  evidence: [tidy:preparatory, tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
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

[Phase 6E](../../../../docs/roadmap.md#phase-6e) · [Output design](../../../../docs/tech-direction/phase-6.md#6e--console-output-and-a-standard-library-written-in-knotforth) · Depends on [ADV-BACKEND-004](ADV-BACKEND-004.md)

Build the first reusable formatting words from the new primitives and structured loops. Share one inspectable kforth source across the compiler and REPLs.

## Behavioral Change

Proposed `space` and `spaces` words work in files, the terminal and the offline playground. Dictionary help identifies library words and shows their definitions.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CORE-006.
- [x] Write a small typed `.kf` library. Specify load order, name collisions, error locations and the behavior of negative counts. Track its source under the appropriate component.
- [x] Check the same bundled source before user definitions on all paths. Preserve user source coordinates and prevent reload, reset or rechecking from replaying effects.
- [x] Add a playground formatting example and a lesson in `docs/learning/`. Ask learners to write another formatting word and compare exact output with a separate answer key.

## Bug Fixes

None recorded.

## Risk + Rollback

Copying the library separately into each build can make the same source print different text on different hosts. Revert library loading as a unit while leaving primitive output available.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Use `65 emit 3 spaces 66 emit cr` to produce A, three spaces, B and a newline on all five paths. Include zero spaces, a numeric output word, a fresh reset and an offline browser run.
- [x] Deliberately change the library count by one. Require a byte comparison to catch it. Reject a conflicting definition with the correct file and line.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Review the preparatory extraction (`0712b58`), tests (`e08a05b`), implementation (`33c5c6c`), learning material (`7ba1c13`) and contracts (`e844175`) separately. The combined advance exceeds the review budget because it includes the cross-host and teaching evidence for one shared library. The synchronized initializer caches immutable checked definitions. No session data is shared.
- Before loading the library, `see spaces` failed with an unknown word and the collision fixture passed. The [library](../../../../src/checker/standard.kf) now loads before user code, and the collision is diagnosed at line 2, column 5. Updated one existing CFUNote anchor after extracting dictionary metadata.
- Passed 123 tests in both profiles, formatting, strict Clippy, 54 compiled host checks and 44 browser suite checks. A rerun passed after an image-picker timeout during concurrent builds. Checked the offline example at 320, 390 and 1280 px in Chromium. No physical device was used.
- [Lessons 21–24](../../../../docs/learning/phase-6e.md) and all eight prompts ran against the terminal with correct and incorrect solutions. [Two scratch builds](../../../evidence/ADV-CORE-006.json) exposed an extra space despite a correct numeric result and the cost of linking unused definitions.

## Check for Understanding

1. After `99 65 emit 3 spaces 66 emit cr`, which bytes appeared and which value can `.s` still see? What changes with a negative count?
2. How does `see spaces` find the original definition after a reset, and what must the body restore for the next `BEGIN`?
3. Which assertion catches an extra `1+` before `BEGIN` in `standard.kf` if `report` still returns 7? Why include a zero count?
4. Why does the conflicting definition in `bad-library.kf` point to line 2, column 5? How would prefixing the file with the library source disturb this diagnostic?
5. Why does `compiled_words` omit unused definitions for `math.kf`? Which exports and artifact measurements reveal a regression even when `square(12)` still returns 144?
