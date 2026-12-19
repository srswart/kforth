---
advance:
  id: "ADV-SYNTAX-007"
  title: "Resolve qualified names and enforce module visibility"
  system: "081-freecast-core"
  primary_component: "syntax"
  components: ["syntax", "checker", "repl", "core", "hosts"]
  started_at: "2026-12-18T15:52:42.017335220+00:00"
  implementation_completed_at: 2026-12-19T01:42:00.578092518Z
  review_time_estimate_minutes: 126
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 72
  risk_flags: ["public_api"]
  evidence: [tidy:preparatory, tdd:red-green, tests:unit, tests:integration, tests:e2e, docs:updated]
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

[Phase 12](../../../../docs/roadmap.md#phase-12) · [Current name rules](../../../../docs/tech-direction/prototype-contract.md#phase-6a-names-and-comments) · Follows [ADV-CHECKER-015](ADV-CHECKER-015.md)

Organize words and user-defined types into namespaces with explicit rules for public and private names.

## Behavioral Change

A caller selects one of two exported words with the same local spelling. Private helpers are visible inside their own module. Existing unqualified programs still resolve as before.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-SYNTAX-007.
- [x] Specify module boundaries, qualified lookup, case folding and collisions with existing Forth word names. Separate module visibility from host export names.
- [x] Resolve types, words and execution tokens to stable definitions. Explain ambiguous references at the use site and identify each candidate.
- [x] Trace a call from the source spelling to the chosen dictionary entry and contrast it with an inaccessible private word.

## Bug Fixes

None recorded.

## Risk + Rollback

Changing lookup order can silently redirect a compiled call. Fall back to the current flat dictionary for existing source and withdraw qualified lookup if old calls change.

## Evidence

- [x] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [x] Resolve two public scale words that multiply by 2 and 3. For input 4 require 8 and 12, regardless of module order.
- [x] Reject private access through direct calls and token lookup. Retest case variants and legacy punctuation names.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-19

- On `work` b2c7f39 separated declaration parsing with all 176 baseline tests passing. All five module tests and the new CLI test in 2a2a347 failed on module syntax. After 44db031, the workspace passed 182 tests and Clippy with warnings denied. Review parsing, checking, the [tests](../../../../tests/modules.rs) and lessons separately.
- [The scale example](../../../../examples/modules.kf) gives 20 on native, WASI, the terminal and offline Wasm. Compiled browser exports returned 8, 12 and −6 with no imports. Both orders of declarations and ambiguous, private, case-folded and saved-token cases passed.
- Ran [lessons 45 and 46](../../../../docs/learning/phase-12.md). The [three notes](../../../evidence/ADV-SYNTAX-007.json) cover lexical binding, diagnostics and generated type names.

## Check for Understanding

1. Trace `4 Double::scale 4 Triple::scale` in `examples/modules.kf`. Why do the two calls to factor choose different bodies?
2. Why does adding a local scale in `tests/modules.rs` leave old bound to Double::scale? What would using only the final dictionary change?
3. Why does `& crc::Crc` still fail in `tests/bindings.rs`? How would you expose a wrapper around crc32 to other modules?
4. How could different source types A_B::C and A::B_C collide during emission? Which part of `record_ident` prevents it?
5. What would break if only direct calls checked visibility? Explain how `tests/fixtures/bad-private.kf` tests a second path and design a similar staged call.
