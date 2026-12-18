---
advance:
  id: "ADV-WEB-009"
  title: "Inspect typed storage and verify a portable buffer example"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "hosts", "core", "repl", "runtime", "backend"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T11:44:53.096614427Z
  review_time_estimate_minutes: 122
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 63
  risk_flags: ["public_api"]
  evidence: [tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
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

[Phase 7](../../../../docs/roadmap.md#phase-7) · [Ownership model](../../../../docs/solution-intent.md#how-the-stack-enforces-ownership) · Depends on [ADV-REPL-005](ADV-REPL-005.md)

Expose enough state to teach lifetime and bounds without exposing raw memory. Combine constants, variables and a managed buffer in a runnable example.

## Behavioral Change

The playground can show the declared type, length and an explicitly bounded preview. A failed edit preserves the last successful view and a reset removes it.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-WEB-009.
- [x] Add a source example that uses a named count and a byte buffer, then returns a scalar checksum. Document the expected byte order and sum.
- [x] Expose a limited snapshot in `src/web` and render it in `web/` with safe text and an accessible empty state. Prevent host-side edits from mutating the session.
- [x] Add portable checks in `tests/hosts.py` and `tests/browser.py`. Publish a loan trace, an off-by-one repair exercise and a separate solution under `docs/learning/`.

## Bug Fixes

None recorded.

## Risk + Rollback

A checksum can hide byte reordering. An unrestricted preview can copy an entire allocation on each keystroke. Remove the inspector and sample while retaining the language checks and scalar probes.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Write 1, 2, 3 and 4 to a four-byte buffer. Verify sum 10 on all five paths. Probe the first and last byte separately to catch a reversal.
- [x] Try an extra write at index 4, reset and reload. Check the prior bytes after rejection, isolation between sessions, an empty preview on reset and bounded display on an offline phone-sized viewport.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- The red inspector test at e54b6cd preceded the implementation at 617dbf6. Review the [checksum](../../../../examples/storage.kf) and offline inspector separately from the [four lessons](../../../../docs/learning/phase-7.md) at 18248e5 and contracts at 6250993. See the [CFUNotes](../../../evidence/ADV-WEB-009.json).
- In v0.5.0 the checksum was 10, with 1 first and 4 last on all five paths. Reversing both index calculations exchanged the endpoints without changing the sum. All eight new practice prompts and counterexamples ran against the terminal REPL.
- 132 Rust tests passed in each profile. Formatting, strict Clippy, 66 host checks and 52 browser checks passed. The first concurrent browser run timed out during file input. An isolated rerun with the same timeout passed, including offline touch, rollback and 16 full-budget reset cycles. Inspected Chromium at 1280, 390 and 320 pixels. No physical phone test.

## Check for Understanding

1. Why reset `sum` inside `checksum` if the declaration already initializes it? Predict two calls with `clear` between them if you remove the reset.
2. Trace the first pass of the loop. Which loan is live when `b!` runs, what does `R@` copy and what goes into the last byte?
3. How can a reversed buffer pass the checksum test? Which exported probes reveal the error without exposing an address?
4. What does the web adapter copy for a 1 MiB buffer? How could you distinguish a vacant slot from a zero-byte allocation or prove that a JavaScript edit is harmless?
5. After a bad write at index 4, what should the console, storage panel and next probe show? How would you compare that with a fresh instance and a reset?
