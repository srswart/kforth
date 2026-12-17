---
advance:
  id: "ADV-SYNTAX-001"
  title: "Parse typed word definitions with source locations"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "core", "hosts"]
  started_at: "2026-12-17T10:21:23Z"
  implementation_completed_at: 2026-12-17T10:36:20.764168816Z
  review_time_estimate_minutes: 15
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: [tdd:red-green, tests:e2e, tests:unit]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: New module with no existing logic to refactor.
    tdd:
      status: applied
  status: complete
---

## Objective

Preserve each word and its source location so mistakes can be explained in kforth terms.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules).

## Behavioral Change

The implementation has the following behavior.

- The parser accepts both milestone files, including export markers, signatures, UTF-8 literals and borrow tokens.
- Bad syntax points at the original file location. No external compiler runs during parsing.

## Planned Implementation Tasks

- [x] Create or confirm the feature branch for ADV-SYNTAX-001.
- [x] Separate source input from CLI formatting before adding token logic.
- [x] Write parser tests for both milestones, bad delimiters, missing terminators, integer range errors and unterminated text.
- [x] Implement the lexer, span tracking and definition parser in src/syntax/. Expose it through src/lib.rs.
- [x] Route syntax errors through src/driver/ while keeping semantic success pending until checking exists.

## Bug Fixes

No defects recorded.

## Risk + Rollback

Byte offsets can misidentify a token following multibyte text.

Disconnect the parser and restore the explicit unavailable-stage diagnostic.

## Evidence

- [x] Record preparatory tidying separately or explain why none was needed.
- [x] Capture the failing test and its passing rerun with the implementation.
- [x] Run parser tests and verify the line and column after a multibyte character and a newline.

## CI Evidence Notes

Local tests only. The checkout has no ARRIVE ruleset bundle or lock for PR rule evaluation and attestation.

## Changes Made

### 2026-12-17

- Started a new parser in `src/syntax/mod.rs` on `work`. Input handling was already separate, so no preparatory refactor was needed.
- The real CLI emitted the unavailable-stage message instead of locating the syntax error in e8e9c75. The rerun passed with the parser in place, including line 2, column 12 after `"café"` in `tests/fixtures/syntax-error.kf`.
- `src/lib.rs` exposes syntax and diagnostics. `src/driver/mod.rs` renders locations for both commands. All four parser tests and five CLI tests passed.

## Check for Understanding

- How does the parser keep a semicolon inside a string literal from ending a word?
- Why does `src/driver/mod.rs` count characters when the spans from `src/syntax/mod.rs` count bytes?
