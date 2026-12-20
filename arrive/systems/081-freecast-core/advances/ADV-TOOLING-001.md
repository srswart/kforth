---
advance:
  id: "ADV-TOOLING-001"
  title: "Map checked workspace revisions back to source files"
  system: "081-freecast-core"
  primary_component: "tooling"
  components: ["tooling", "packages", "syntax", "checker", "core"]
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

[Phase 20](../../../../docs/roadmap.md#phase-20) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules) · Follows [ADV-WEB-019](ADV-WEB-019.md)

Give editor services one consistent view of unsaved sources, locked libraries, generated words and related diagnostic locations.

## Behavioral Change

An edit can trigger checking without saving or executing code. A diagnostic points to the correct revision, file and token.

Recheck complete callers from an immutable set of buffers. Keep paths separate from declared module names. Compare a UTF-16 range with the CLI column after replacing é with 🦀 and compare an empty current report with an obsolete one.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Extend the mapping used by `src/libraries.rs` and `src/lib.rs` to retain file identities, primary and related spans, expansion origins and negotiated editor positions.
- [ ] Build immutable workspace revisions under `src/tooling/`. Overlay open buffers, invalidate affected dependents and drop obsolete results. Compare with a fresh full check.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Stale offsets may highlight an unrelated owner. Recheck the complete snapshot whenever incremental results cannot be reconciled.

## Evidence

- [ ] Map both sites of `tests/fixtures/loan-error.kf` through edits involving an emoji and CRLF. Round-trip byte spans and UTF-16 positions in root and library files.
- [ ] Change an unsaved dependency twice and reverse completion order. Deliver only the newest diagnostics and restore the disk version when closed.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. At the conflicting borrow in `loan-error.kf`, which values occupy the data stack?
2. How does `Diagnostic.borrow_span` travel from `src/lib.rs` through a combined library source to the correct open file?
3. Why does a single emoji advance a UTF-16 position differently from a UTF-8 offset?
4. How would you locate an error inside a generated word at both the recipe and the expansion site?
