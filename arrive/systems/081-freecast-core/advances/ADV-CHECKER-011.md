---
advance:
  id: "ADV-CHECKER-011"
  title: "Check execution tokens against the stack effect of their targets"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "runtime", "backend", "repl"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T12:47:38.975609299Z
  review_time_estimate_minutes: 80
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 39
  risk_flags: [public_api]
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

[Phase 8](../../../../docs/roadmap.md#phase-8) · [Current dictionary rules](../../../../docs/tech-direction/prototype-contract.md#source-and-stack-rules) · Depends on [ADV-SYNTAX-005](ADV-SYNTAX-005.md)

Make a word a stack value that can be selected and invoked while preserving the guarantees of a direct call.

## Behavioral Change

Quoting a known word pushes a typed token. Execution consumes the token and invokes one eligible target. An integer, a mismatched signature or a forbidden move is rejected before dispatch.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-CHECKER-011.
- [x] Specify a quotation form and `execute`, including collisions with existing names. Start with earlier checked user definitions. Decide how tokens can be copied, stored and passed internally. Keep them out of scalar host exports.
- [x] Represent target identity and stack effect in `src/checker`. Reuse direct-call checks for moves and loans. Only join alternatives with compatible effects and valid targets in the current dictionary.
- [x] Implement checked dispatch in `src/runtime` and generate a closed set of calls in `src/backend`. Preserve call limits, diagnostics and result IDs. Never accept raw function addresses from source.
- [x] Define how `src/repl` preserves token identity across dictionary growth and invalidates obsolete targets on reset or program replacement.

## Bug Fixes

None recorded.

## Risk + Rollback

Dispatch by an unchecked dictionary index could call a word with a different ownership contract. Disable quotation and indirect calls together and keep direct dictionary lookup available.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Select increment or decrement using opposite flags. Starting at 41, verify 42 and 40 and compare with the direct calls. Verify that a generated adder can also be quoted.
- [x] Reject an integer as a token, an unknown target, incompatible branch effects and an indirect move of a borrowed owner. Check that an old token cannot dispatch to a new word at a reused index.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Tests in e6c4187 failed before implementing [quotation and execution](../../../../docs/tech-direction/prototype-contract.md#phase-8-execution-tokens). Tests cover incompatible joins, borrowed owners, growth and replacement. The backend shares direct-call argument construction.
- 137 Rust tests and strict Clippy passed. The [fixture](../../../../tests/fixtures/tokens.kf) returned 82 on native and WASI. Node Wasm produced 42, 40, 12, 0 and 4 for both choices, nested depth, no arguments and a buffer owner. Reanchored the existing depth CFUNote when the call logic moved. See [new notes](../../../evidence/ADV-CHECKER-011.json).

## Check for Understanding

1. Predict the stack for `7 41 ' inc execute`. How does a token differ from a plain integer?
2. Why do the signature representative and actual target both need relocation after checking the library?
3. Which operation fails in `4 buffer & >R ' size execute R> drop`? How could you repair the loan?
4. How can two words have the same kforth effect while one needs an extra hidden Rust argument? How does dispatch preserve depth?
5. Which lifecycle transitions keep an existing token meaningful when names are added, reset or reused?
