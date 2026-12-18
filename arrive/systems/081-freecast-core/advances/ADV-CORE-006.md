---
advance:
  id: "ADV-CORE-006"
  title: "Load and teach a portable standard library written in kforth"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "syntax", "checker", "backend", "runtime", "repl", "web", "hosts"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: []
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: planned
---

## Objective

[Phase 6E](../../../../docs/roadmap.md#phase-6e) · [Output design](../../../../docs/tech-direction/phase-6.md#6e--console-output-and-a-standard-library-written-in-kforth) · Depends on [ADV-BACKEND-004](ADV-BACKEND-004.md)

Build the first reusable formatting words from the new primitives and structured loops. Share one inspectable kforth source across the compiler and REPLs.

## Behavioral Change

Proposed `space` and `spaces` words work in files, the terminal and the offline playground. Dictionary help identifies library words and shows their definitions.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-CORE-006.
- [ ] Write a small typed `.kf` library. Specify load order, name collisions, error locations and the behavior of negative counts. Track its source under the appropriate component.
- [ ] Check the same bundled source before user definitions on all paths. Preserve user source coordinates and prevent reload, reset or rechecking from replaying effects.
- [ ] Add a playground formatting example and a lesson in `docs/learning/`. Ask learners to write another formatting word and compare exact output with a separate answer key.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

Copying the library separately into each build can make the same source print different text on different hosts. Revert library loading as a unit while leaving primitive output available.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Use `65 emit 3 spaces 66 emit cr` to produce A, three spaces, B and a newline on all five paths. Include zero spaces, a numeric output word, a fresh reset and an offline browser run.
- [ ] Deliberately change the library count by one. Require a byte comparison to catch it. Reject a conflicting definition with the correct file and line.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What output and stack should `0 spaces` leave?
2. Which part of the proposed `spaces` definition requires looping, and what must survive each repeat?
3. How would `see spaces` distinguish a definition in kforth from a Rust primitive?
4. Which source location should a learner see if a user definition fails after library loading?
