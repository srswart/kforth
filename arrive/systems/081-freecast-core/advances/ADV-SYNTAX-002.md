---
advance:
  id: "ADV-SYNTAX-002"
  title: "Read Forth names and comments with original source spans"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "checker", "backend", "repl", "core", "hosts"]
  started_at: "2026-12-18T04:16:09.351168769+00:00"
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

Use Forth-style punctuation and comments in definitions and interactive expressions. See the [Phase 6A contract](../../../../docs/tech-direction/prototype-contract.md).

## Behavioral Change

Users can mix case and add comments while preserving string contents, source locations and the spelling of exported symbols.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-SYNTAX-002.
- [ ] Distinguish typed signatures, comments and strings in the parser.
- [ ] Resolve calls, commands and entry points consistently. Show the checked effect in the dictionary.
- [ ] Document and exercise compatibility changes.

## Bug Fixes

None recorded.

## Risk + Rollback

Folding a whole file could change string bytes. Textual signature extraction could mistake a comment for a type.

Restore the previous lexical rules and case-sensitive resolution together.

## Evidence

- [ ] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [ ] Check multiline and malformed input, diagnostics, dictionary effects and names in generated Rust.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- How does a comment differ from a signature?
- What spelling reaches a host?
- How could a commented line affect a later error?
- What prevents a numeric literal becoming a name?
