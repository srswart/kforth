---
advance:
  id: "ADV-WEB-005"
  title: "Teach and verify Phase 6A in the playground and across hosts"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "hosts", "core", "checker"]
  started_at: "2026-12-18T04:16:09.351168769+00:00"
  implementation_completed_at: 2026-12-18T04:33:32.514767512Z
  review_time_estimate_minutes: 104
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 52
  risk_flags: []
  evidence: [tdd:red-green, tests:integration, tests:e2e, docs:updated]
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

Make the new vocabulary discoverable and verify that the editor and console teach the checked rules. See the [Phase 6A contract](../../../../docs/tech-direction/prototype-contract.md).

## Behavioral Change

The playground includes an executable stack example, highlighting, guide and matching dictionary help. Lessons and public practice cover prediction, repair and generation.

## Planned Implementation Tasks

- [x] Confirm the feature branch for ADV-WEB-005.
- [x] Extend the editor and guide for names, comments and stack operations.
- [x] Run a new fixture on every execution path and compare errors.
- [x] Publish and verify separate practice prompts and solutions.

## Bug Fixes

None recorded.

## Risk + Rollback

Editor coloring may disagree with parsing. Commutative operations can hide a wrong shuffle.

Revert the new starter and highlighting while keeping tests for the underlying language.

## Evidence

- [x] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [x] Verify browser, native, WASI, terminal and offline touch cases and a deliberately wrong answer.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- The browser test first failed on the missing Stack words example. Added the starter, comment highlighting, case-aware help and reset handling. A separate failing REPL assertion led to copy errors that explain why the operation is unsafe.
- The stack fixture returned 13726 through native execution, WASI, compiled browser Wasm and both REPLs. The host check caught a deliberately wrong expected answer of 13725. The new invalid loan fixture produced matching diagnostics.
- Local checks passed with 72 Rust tests, formatting, Clippy, 21 compiled host cases and 24 browser checks including offline Chromium at a 390 px touch viewport. No physical phone was tested.
- Ran all eight lessons and 16 public practice prompts in docs/learning with counterexamples. Added separate v0.4 answers and two question-linked observations in arrive/evidence/ADV-WEB-005.json.

## Check for Understanding

- In tests/browser.py, why can the quoted stack row show two backslashes when the editor highlights one? How would you detect a change in the actual string?
- In examples/stack.kf, which two word bodies could you exchange without changing MAIN? How do the individual export checks in tests/hosts.py expose that error?
- What stack does the Stack words example leave after each of 2SWAP, pack-pair and DEPTH, and which order appears in the inspector?
- How does web/editor.js keep a comment containing a quote from swallowing the next string? Where is the signature distinguished from a comment?
- For W4 in docs/learning/checks.md, what wrong solution can pass both pixel probes? What extra evidence does see provide?
