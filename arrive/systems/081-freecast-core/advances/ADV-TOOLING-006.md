---
advance:
  id: "ADV-TOOLING-006"
  title: "Show specification diagnostics for the current Zed revision"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "core", "checker", "runtime", "backend"]
  started_at: "2026-12-20T18:22:25Z"
  implementation_completed_at: 2026-12-21T01:13:15Z
  review_time_estimate_minutes: 30
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 110
  risk_flags: ["concurrency"]
  evidence: ["tdd:red-green", "tests:unit", "tests:integration", "tests:e2e", "docs:updated", "ci:passed"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: "The existing worker accepted immutable snapshots. The explicit test action changes the result type and invalidation rules."
    tdd:
      status: applied
  status: complete
---

## Objective

[Phase 20B](../../../../docs/roadmap.md#phase-20b) · [Design](../../../../docs/tech-direction/specifications-and-synthesis.md) · [Exercise](../../../../docs/learning/roadmap-20a-20e.md#experiment-b)

Depends on [ADV-CORE-014](ADV-CORE-014.md), [ADV-TOOLING-005](ADV-TOOLING-005.md).

Publish compiler errors and explicitly requested assertion and contract results in Zed.

## Behavioral Change

Map a failing clause and its related call across UTF-16 edits. A corrected revision clears the report. Opening or editing a file must never execute its laws.

## Implementation Tasks

- [x] Inspected `src/tooling/lsp` and the relevant CFUNotes on the working branch.
- [x] Reproduced the failing case before implementation.
- [x] Extend source mapping, LSP transcripts and `editors/` syntax coverage. Distinguish static errors from run results and discard stale responses.
- [x] Verified the lesson, counterexample and exercise. Updated the questions and checked CFUNote anchors.

## Bug Fixes

The first protocol test lacked a command. A subsequent stepping test exposed an extra data value before comparison. Both regressions pass.

## Risk + Rollback

An old runtime failure can obscure a repaired clause. Drop execution overlays and preserve live static diagnostics.

## Evidence

- [x] `cargo test --test lsp` and `cargo test --test debug` passed. The grammar passed three corpus cases and 39 file parses. The Zed extension passed four tests and built for Wasm.
- [x] Verified [Lesson 120](../../../../docs/learning/phase-20b.md#120--which-error-should-zed-show) and the [host controls](../../../../docs/evaluations/phase-20b.md).
- [x] Checked the [CFUNote](../../../evidence/ADV-TOOLING-006.json) and its question link.

## CI Evidence Notes

Local checks included strict Clippy, 368 workspace tests, the five-runner controls and the offline browser suite. The [report](../../../../docs/evaluations/phase-20b.md) records the environment and limits. The combined phase scored 110 at `9742615` relative to `c869a31`. Review the focused commits below separately. The order keeps one language change traceable across the shared checker, interpreter and both emitters.

## Changes Made

Added the revision-bound `kforth.test` action, separate runtime diagnostics, related calls and law highlighting. Kept hidden slot reads out of debugger stacks. See `5d50de3`, `fae7f86`, `bc32eca` and `0f6834d`.

## Check for Understanding

1. How many UTF-16 units does the emoji add to the clause’s column?
2. How does `src/tooling/lsp/mod.rs` keep ordinary document checks separate from execution?
3. Why did the debugger display two copies before `0>` when the interpreter used one?
4. What response should a previous action receive after a repair?
5. How would a changed library invalidate a command if the root version stayed fixed?
