---
advance:
  id: "ADV-WEB-015"
  title: "Compile an in-memory project inside browser Wasm"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "backend", "checker", "packages"]
  started_at: "2026-12-19T13:08:22Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 65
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

[Phase 17](../../../../docs/roadmap.md#phase-17) · [Design reference](../../../../docs/tech-direction/repl-contract.md#browser-boundary) · Follows [ADV-HOSTS-012](ADV-HOSTS-012.md)

Expose a browser compiler that accepts root text and attached libraries and returns validated direct Wasm bytes or located diagnostics.

## Behavioral Change

Compiling a file uses its current editor contents. It never executes the file or reads definitions from the running REPL.

## Planned Implementation Tasks

- [x] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Exercise `src/libraries.rs`, `kforth::check` and `backend::emit_wasm` from a filesystem-free adapter in `src/web/mod.rs`. Specify input, artifact and diagnostic limits.
- [ ] Return copied bytes, export signatures and source identities through `web/engine.js`. Keep session requests separate and test failures after a successful compile.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

Reusing a mutable Wasm view could corrupt a previous artifact. Copy responses before another request and disable just the compile API on failure.

## Evidence

- [ ] Compile `examples/math.kf` and the shared library project offline. Verify an independent instance returns 49 for `calculate(3,4)` and agrees with the CLI.
- [ ] Accept a browser file with exports and no `main`. Reject a missing import, a bad loan and a file without exports. Preserve a live REPL stack and never return cached bytes with an error.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What should happen to a 9 left in the console when a compiled export returns 49?
2. Where must `web/engine.js` copy bytes before reusing the memory owned by `src/web/mod.rs`?
3. Why can a file without `main` compile for the browser even when a native build rejects it?
4. How would you test that two compiler clients cannot exchange attached libraries accidentally?
