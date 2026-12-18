---
advance:
  id: "ADV-BACKEND-004"
  title: "Carry program text across native, WASI and browser boundaries"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "core", "hosts", "runtime", "web"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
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

[Phase 6E](../../../../docs/roadmap.md#phase-6e) · [Output design](../../../../docs/tech-direction/phase-6.md#6e--console-output-and-a-standard-library-written-in-kforth) · Depends on [ADV-REPL-004](ADV-REPL-004.md)

Compile output words with a portable interface and preserve the existing result convention for programs without output.

## Behavioral Change

Native and WASI commands produce predictable bytes. Browser callers can collect the output of a call independently of its scalar result and of earlier calls.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-BACKEND-004.
- [ ] Document the boundary between program text and the command result. Choose a bounded browser transfer mechanism that preserves integer exports and compatibility for pure programs.
- [ ] Lower writes and successful publication in `src/backend/mod.rs`. Define buffer ownership, behavior on traps and reset between calls.
- [ ] Extend `tests/hosts.py` to verify output bytes, return values and failure diagnostics separately, including the existing no-output fixtures.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

One reused buffer could expose stale output or a memory view invalidated by Wasm growth. Disable text-emitting builds on unsupported targets and preserve the original pure scalar interface.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Use a word that emits A and a newline and returns 7. Check program text and numeric result on every compiled target. Keep the math example’s exact output unchanged.
- [ ] Make a browser call trap after writing, then call again in the same instance. Require no leaked bytes. Verify isolation in a second instance.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Which bytes came from `EMIT` and which came from the native entry wrapper in `src/backend`?
2. What should a browser caller see after a second successful call that writes nothing?
3. How can a trapping call leave hidden state even if the host never reads the failed result?
4. How would you test UTF-8 text across a Wasm memory growth event?
