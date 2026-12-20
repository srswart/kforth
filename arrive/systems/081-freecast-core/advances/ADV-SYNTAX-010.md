---
advance:
  id: "ADV-SYNTAX-010"
  title: "Parse goal declarations and vocabulary restrictions"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "repl"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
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

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-HOSTS-015](ADV-HOSTS-015.md).

Parse one goal signature with optional intent, restrictions, contracts and examples, preserving each source range.

## Behavioral Change

Continue an unfinished goal at the prompt. Reject duplicate `using:` lists, malformed `loops: allow` and a body placed after the assertions.

## Planned Implementation Tasks

- [ ] Inspect `src/syntax/mod.rs` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Keep body-only parsing separate from file declarations. Test reserved names, mixed case, module names and punctuation inside the intent string.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A declaration inside candidate text can alter following source. Reject goal input while retaining standalone tests and laws.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. What terminates the list in `using: >r max r> min`?
2. Where should a parser store an intent string so it never executes?
3. How would an extra terminator escape into the following definition?
4. What diagnostic distinguishes an open multiline prompt from an incomplete file?
