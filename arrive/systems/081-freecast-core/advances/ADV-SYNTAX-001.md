---
advance:
  id: "ADV-SYNTAX-001"
  title: "Parse typed word definitions with source locations"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "core"]
  started_at: "2026-12-17T10:21:23Z"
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
  status: planned
---

## Objective

Preserve each word and its source location so mistakes can be explained in kforth terms.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules).

## Behavioral Change

After this advance:

- The parser accepts both milestone files, including export markers, signatures, UTF-8 literals and borrow tokens.
- Bad syntax points at the original file location. No external compiler runs during parsing.

## Planned Implementation Tasks

- [ ] Create or confirm the feature branch for ADV-SYNTAX-001.
- [ ] Separate source input from CLI formatting before adding token logic.
- [ ] Write parser tests for both milestones, bad delimiters, missing terminators, integer range errors and unterminated text.
- [ ] Implement the lexer, span tracking and definition parser in src/syntax/. Expose it through src/lib.rs.
- [ ] Route syntax errors through src/driver/ while keeping semantic success pending until checking exists.

## Bug Fixes

No defects recorded.

## Risk + Rollback

Byte offsets can misidentify a token following multibyte text.

Disconnect the parser and restore the explicit unavailable-stage diagnostic.

## Evidence

- [ ] Record preparatory tidying separately or explain why none was needed.
- [ ] Capture the failing test and its passing rerun with the implementation.
- [ ] Run parser tests and verify the line and column after a multibyte character and a newline.

## CI Evidence Notes

Attach the CI run or record external results with `arrive evidence record` after `arrive pr check --strict`.

## Changes Made

Implementation pending.

## Check for Understanding

- Which span in src/syntax/ identifies the missing end of a definition?
- How can the checker distinguish a quoted word from a call?
