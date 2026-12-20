---
advance:
  id: "ADV-TOOLING-006"
  title: "Show specification diagnostics for the current Zed revision"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "core"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["concurrency"]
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

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-CORE-014](ADV-CORE-014.md), [ADV-TOOLING-005](ADV-TOOLING-005.md).

Publish compiler errors and explicitly requested assertion and contract results in Zed.

## Behavioral Change

Map a failing clause and its related call across UTF-16 edits. A corrected revision clears the report. Opening or editing a file must never execute its laws.

## Planned Implementation Tasks

- [ ] Inspect `src/tooling/lsp` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Extend source mapping, LSP transcripts and `editors/` syntax coverage. Distinguish static errors from run results and discard stale responses.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

An old runtime failure can obscure a repaired clause. Drop execution overlays and preserve live static diagnostics.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. Which location should lead a diagnostic for an invalid slot?
2. Where is a runner byte offset translated to a Zed column?
3. What fault would make an emoji move the highlight by one column?
4. How should a delayed test result behave after an unsaved edit?
