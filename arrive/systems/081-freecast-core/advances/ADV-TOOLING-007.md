---
advance:
  id: "ADV-TOOLING-007"
  title: "Navigate open goals and accepted body origins in Zed"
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

[Phase 20C](../../../../docs/roadmap.md#phase-20c) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-c)

Depends on [ADV-CORE-015](ADV-CORE-015.md), [ADV-TOOLING-006](ADV-TOOLING-006.md).

Show unresolved and stale goals and navigate from a verified word to its source and lock origin.

## Behavioral Change

Open a missing solution in Zed, locate the solve hint and reload an accepted lock. Invalidate it with an unsaved example edit without running search.

## Planned Implementation Tasks

- [ ] Inspect `src/tooling/lsp` and the relevant CFUNotes on the working branch.
- [ ] Write a failing regression for the acceptance case and its counterexample before implementing the change.
- [ ] Track source and lock revisions together. Reuse compiler diagnostics, expose safe origin metadata and avoid executing arbitrary code on passive editor reads.
- [ ] Add a worked trace, a counterexample and a reproducible exercise with a separate answer. Refresh the questions and review CFUNote anchors.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A stale origin can mislead reviewers. Clear resolved decorations on any uncertain revision and preserve ordinary navigation.

## Evidence

- [ ] Separate any behavior-preserving preparation from the failing and passing tests.
- [ ] Record the focused unit test and a cross-component regression with commands and outcomes.
- [ ] Run applicable host checks on portable behavior and report unsupported paths explicitly.

## CI Evidence Notes

Link the applicable CI run or record external verification with `arrive pr check --strict` and `arrive evidence record` before merge.

## Changes Made

Planned. Implementation and verification are pending.

## Check for Understanding

1. What should hover show for a goal with no body?
2. How do the source and lock versions determine whether a diagnostic is current?
3. Why is launching solve on file open unsafe?
4. How should a definition link behave when the lock changes outside Zed?
