---
advance:
  id: "ADV-CORE-004"
  title: "Make compiler learning and kforth practice part of each change"
  system: "081-freecast-core"
  primary_component: "core"
  components: ["core", "checker", "runtime", "backend", "repl", "hosts"]
  started_at: "2026-12-18T01:58:51.115256299+00:00"
  implementation_completed_at: 2026-12-18T02:04:53.857093876Z
  review_time_estimate_minutes: 41
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 19
  risk_flags: []
  evidence: [docs:updated, enablement:artifact, tests:unit, tests:integration]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: enablement
  facets: [software]
  work_products: [documentation]
  status: complete
---

## Objective

Make each language advance a lesson in implementing kforth and a source of independently checkable practice for a person or a small model.

## Outcome

[Project instructions](../../../../AGENTS.md#teach-as-we-implement) now ask contributors to capture examples and experimental findings as work progresses. Four [lessons](../../../../docs/learning/README.md) provide 16 prediction and implementation questions. The [practice set](../../../../docs/learning/practice.jsonl) and [answer key](../../../../docs/learning/checks.md) support independent attempts at eight tasks. Public practice stays separate from future held-out model evaluation.

## Planned Work

- [x] Confirm the work branch and inspect existing questions, notes and source paths.
- [x] Capture the workflow in AGENTS.md and give learners a starting point.
- [x] Trace programs through the checker, interpreter, compiler and terminal.
- [x] Separate reusable prompts from solutions and check them with correct and deliberately incorrect programs.
- [x] Record experimental findings with CFUNote and verify their anchors.

## Bug Fixes

No language changes.

## Risk + Rollback

Public worked answers can leak into a later evaluation. Keep held-out tasks outside the teaching corpus. The guidance and lessons can be reverted independently of the compiler. Withdraw obsolete annotations through CFUNote.

## Evidence

- Ran all four lessons, failing variants and eight practice tasks against v0.3 at `8fdbc1c`. Checked source definitions with the CLI and observed stack, diagnostics and recovery in fresh sessions.
- Negative controls for R1 and R2 failed checking. Two plausible wrong definitions for W1 and W2 passed checking but produced 23 and 149 in native builds, where 13 and 29 were required.
- Inspected the generated Rust for `weighted`. Ran the workspace test suite with 61 passes. The [saved CFUNotes](../../../evidence/ADV-CORE-004.json) link four observations to questions 1–4 through `serves`. All four imports were accepted and verified.
- No model was run. The checks validate the teaching examples only.

## CI Evidence Notes

Local verification only. No remote CI run. The ARRIVE build lacks automatic question generation, so the questions were written and checked manually. Attestation was skipped because the checkout has no ARRIVE lock.

## Changes Made

### 2026-12-18

- Added the learning workflow to `AGENTS.md` and linked the lessons from `docs/development.md`.
- Added lessons, practice questions and a separate answer key under `docs/learning/`. The proposed Phase 6 word `over` appears in a design exercise.
- Recorded importable observations under `arrive/evidence/ADV-CORE-004.json` and updated the plan.

## Check for Understanding

1. In D1, how could the diagnostic from `red` be identical for two different mistakes? Trace the top three types for each input.
2. Why might inserting a single `swap` in a frequently called word affect the interpreter's instruction budget even if the emitted Rust has the same effect?
3. In the R2 exercise, why could a terminal grader accept a rejected edit if it checked only exit status and the last stack? Which other evidence matters?
4. Which W2 probe exposes a coordinate swap that the original sample misses? Why does changing the input picture help?
5. In the proposed `over` exercise, which value would need a fresh ID? Which cases must the checker reject before executing it?
6. What should a new language advance publish for learners and what should a future model evaluation keep out of the prompt?
