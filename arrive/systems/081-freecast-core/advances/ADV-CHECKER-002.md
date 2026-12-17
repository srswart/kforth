---
advance:
  id: "ADV-CHECKER-002"
  title: "Thread owned strings through words and require explicit cloning"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "backend", "hosts", "syntax", "core"]
  started_at: "2026-12-17T10:22:06Z"
  implementation_completed_at: 2026-12-17T11:35:41.447116582Z
  review_time_estimate_minutes: 65
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 34
  risk_flags: ["public_api"]
  evidence: [tidy:preparatory, tdd:red-green, tests:unit, tests:integration, tests:e2e]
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

Test whether ordinary Forth composition can transfer a Rust String without accidental copies.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#acceptance-cases).

## Behavioral Change

- A word can take an owned string, append text and return ownership. A clone can be changed and destroyed independently.
- The checker rejects dup on an owner, use after consumption and owned values at the browser boundary. Only static text and integers are copyable.

## Planned Implementation Tasks

- [x] Create or confirm the feature branch for ADV-CHECKER-002.
- [x] Separate copy eligibility from the stack shuffle logic in src/checker/.
- [x] Test greet, clone independence, explicit drop, a second drop on an empty stack and an illegal String export before adding support.
- [x] Add literal text, string, append, clone and ownership transfer at calls to the checker and src/backend/. Escape data as Rust literals.
- [x] In tests/ build a word that constructs, appends and drops a string before returning an integer on every host. Verify returned text directly in a generated Rust unit test.

## Bug Fixes

No defects recorded.

## Risk + Rollback

An implicit clone could hide an invalid second use. An unescaped literal could alter the generated source.

Reject owned string operations again in the checker and revert their Rust mappings while retaining arithmetic.

## Evidence

- [x] Record preparatory tidying separately or explain why none was needed.
- [x] Capture the failing test and its passing rerun with the implementation.
- [x] Check that greet produces Hi! and a separately modified clone leaves the original unchanged.
- [x] Inspect generated moves and drops, verify rejected cases never call Cargo and rerun the three-host suite.

## CI Evidence Notes

Verified locally. No remote CI run recorded. The checkout has no ARRIVE ruleset bundle or lock for PR rule evaluation or attestation.

## Changes Made

### 2026-12-17

- On `work`, ffea6c5 separated signature and operand handling. The prior 26 tests stayed green. In 7de579a two new checker tests and the generated Rust test failed at the string restriction.
- `src/checker/mod.rs` checks operand types, call signatures and results. `src/syntax/mod.rs` distinguishes copyable literals from owners. `src/backend/mod.rs` emits ownership transfers, explicit clones and destruction.
- All 28 tests passed. `tests/ownership.rs` verified Hi!, independent mutation of a clone and verbatim backslashes in generated Rust. `tests/cli.rs` rejected duplicate ownership without a Rust toolchain on the search path. Clippy passed.
- `tests/hosts.py` ran math and owned-string fixtures on Linux, Chromium and Wasmtime. All returned 49 and 7 respectively, and both browser modules had zero imports.
- Retired the old stack-height assumption with CFUNote. Added a measured note on the owned fixture, recorded in [the import data](../../../evidence/ADV-CHECKER-002.json).

## Check for Understanding

- How does `require_type` catch a word that promises String but returns one integer?
- Which IDs survive `clone` in `src/checker/mod.rs`, and how does `emit_word` ensure only the new owner needs a binding?
