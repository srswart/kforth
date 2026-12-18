---
advance:
  id: "ADV-WEB-009"
  title: "Inspect typed storage and verify a portable buffer example"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "hosts", "core", "repl", "runtime", "backend"]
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

[Phase 7](../../../../docs/roadmap.md#phase-7) · [Ownership model](../../../../docs/solution-intent.md#how-the-stack-enforces-ownership) · Depends on [ADV-REPL-005](ADV-REPL-005.md)

Expose enough state to teach lifetime and bounds without exposing raw memory. Combine constants, variables and a managed buffer in a runnable example.

## Behavioral Change

The playground can show the declared type, length and an explicitly bounded preview. A failed edit preserves the last successful view and a reset removes it.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-WEB-009.
- [ ] Add a source example that uses a named count and a byte buffer, then returns a scalar checksum. Document the expected byte order and sum.
- [ ] Expose a limited snapshot in `src/web` and render it in `web/` with safe text and an accessible empty state. Prevent host-side edits from mutating the session.
- [ ] Add portable checks in `tests/hosts.py` and `tests/browser.py`. Publish a loan trace, an off-by-one repair exercise and a separate solution under `docs/learning/`.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A checksum can hide byte reordering. An unrestricted preview can copy an entire allocation on each keystroke. Remove the inspector and sample while retaining the language checks and scalar probes.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Write 1, 2, 3 and 4 to a four-byte buffer. Verify sum 10 on all five paths. Probe the first and last byte separately to catch a reversal.
- [ ] Try an extra write at index 4, reset and reload. Check the prior bytes after rejection, isolation between sessions, an empty preview on reset and bounded display on an offline phone-sized viewport.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What is the sum after reversing the example bytes, and which observation exposes the reversal?
2. Which data should cross the Wasm boundary for a long buffer preview?
3. Why must `tests/browser.py` read a byte again after changing a JavaScript snapshot?
4. How would you adapt the bounds exercise to an empty buffer?
