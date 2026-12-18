---
advance:
  id: "ADV-SYNTAX-002"
  title: "Read Forth names and comments with original source spans"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "checker", "backend", "repl", "core", "hosts"]
  started_at: "2026-12-18T04:16:09.351168769+00:00"
  implementation_completed_at: 2026-12-18T04:19:55.601546829Z
  review_time_estimate_minutes: 53
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 26
  risk_flags: []
  evidence: [tidy:preparatory, tdd:red-green, tests:unit, tests:integration]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: applied
    tdd:
      status: applied
  status: complete
---

## Objective

Use Forth-style punctuation and comments in definitions and interactive expressions. See the [Phase 6A contract](../../../../docs/tech-direction/prototype-contract.md).

## Behavioral Change

Users can mix case and add comments while preserving string contents, source locations and the spelling of exported symbols.

## Planned Implementation Tasks

- [x] Confirm the feature branch for ADV-SYNTAX-002.
- [x] Distinguish typed signatures, comments and strings in the parser.
- [x] Resolve calls, commands and entry points consistently. Show the checked effect in the dictionary.
- [x] Document and exercise compatibility changes.

## Bug Fixes

None recorded.

## Risk + Rollback

Folding a whole file could change string bytes. Textual signature extraction could mistake a comment for a type.

Restore the previous lexical rules and case-sensitive resolution together.

## Evidence

- [x] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [x] Check multiline and malformed input, diagnostics, dictionary effects and names in generated Rust.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Separated scanning from whitespace handling in src/syntax/mod.rs and replaced signature text splitting in src/repl/mod.rs. The original 61 workspace tests passed before introducing the new tests.
- Five new tests failed against v0.3. Case-insensitive lookup, source-preserving tokenization and comment continuation passed the workspace suite and Clippy. Updated two obsolete numeric-name cases to distinguish mixed names from out-of-range decimals.
- Recorded two observations in arrive/evidence/ADV-SYNTAX-002.json. See docs/tech-direction/prototype-contract.md for compatibility.

## Check for Understanding

- How do signed decimals differ from names like `2*` and `-rot`?
- What happens to a text-based signature extractor if an introductory comment contains a parenthesis?
- Why does `2-times?` resolve inside kforth but fail as a host call for an export named `2-Times?`?
- Which character closes a comment containing a quotation mark, and why does the same character inside a string behave differently?
- What must reset clear after an incomplete multiline comment?
