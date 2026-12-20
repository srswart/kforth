---
advance:
  id: "ADV-TOOLING-002"
  title: "Publish live compiler diagnostics over the Language Server Protocol"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "core", "checker"]
  started_at: "2026-12-19T13:11:00Z"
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
  status: in_progress
---

## Objective

[Phase 20](../../../../docs/roadmap.md#phase-20) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules) · Follows [ADV-TOOLING-001](ADV-TOOLING-001.md)

Make kforth checking available to editors through a local standard input and output service.

## Behavioral Change

Opening or changing a file publishes versioned diagnostics and related locations. Fixing it clears them without running the program.

Run `kforth lsp` as a local subprocess. Compare a discarded result with an accepted empty report, and compare the UTF-8 frame length with a UTF-16 edit coordinate. Replay the session against the installed command without a compiler or editor plugin.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Implement initialization, capability negotiation, open/change/close, cancellation and shutdown under `src/tooling/`. Reserve stdout for framed protocol messages.
- [ ] Translate workspace results into Language Server Protocol diagnostics. Test full and supported incremental changes, dependency edits, malformed requests and shutdown.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Out-of-date errors can survive a successful edit. Clear invalidated results and fall back to full-document synchronization when needed.

## Evidence

- [ ] Replay a recorded session that opens a bad loan, follows its related location, fixes the source and receives an empty diagnostic set for the new revision.
- [ ] Cancel an older check and close an unsaved file. Confirm no stale diagnostics, stray stdout or execution of a source-level side effect.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which diagnostic should disappear after the live loan is consumed before the next borrow?
2. Where should a compiler span acquire a document version in the workspace-to-server path?
3. What would a debug print on stdout do to a framed protocol reply?
4. How would you test that changing one library refreshes all affected open callers?
