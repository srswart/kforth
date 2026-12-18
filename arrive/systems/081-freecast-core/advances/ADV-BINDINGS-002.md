---
advance:
  id: "ADV-BINDINGS-002"
  title: "Describe checked Rust bindings independently of the image library"
  system: "081-freecast-core"
  primary_component: "bindings"
  components: ["bindings", "checker", "backend", "runtime", "repl"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T13:46:36.549447753Z
  review_time_estimate_minutes: 54
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 27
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

[Phase 9](../../../../docs/roadmap.md#phase-9) · [Rust integration](../../../../docs/solution-intent.md#portability-and-rust-integration) · Depends on [ADV-WEB-010](ADV-WEB-010.md)

Make the contract for adding a Rust operation explicit, using the six existing image words to demonstrate what must be preserved.

## Behavioral Change

Every approved operation has a name, checked effect, ownership rules, error policy and implementation for each supported execution path. Help and type checking agree on the contract.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-BINDINGS-002.
- [x] Inventory `src/bindings/mod.rs`, `src/checker`, `src/runtime` and `src/backend`. Separate stable operation identity and typed effects from Rust function paths, wrapper calls and Cargo details.
- [x] Define how a binding takes an owner or consumes a shared or exclusive loan, what it returns and how work is charged. Require a specified error mapping for fallible operations. Reject escaping references and unhandled signatures.
- [x] Move the image operations to the common representation. Preserve the integer and image meanings of `invert`. Validate name collisions, wrapper coverage and dictionary help.
- [x] Check that user source, generated definitions and staged expressions cannot use registration to invoke arbitrary Rust code or bypass an effect restriction.

## Bug Fixes

None recorded.

## Risk + Rollback

An incomplete operation table could let checking succeed for a call that one execution path cannot handle. Restore the existing image dispatch until every registered effect is covered on both paths.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Compare help, checked effects and actual results for all six image words before and after migration. Run the existing image program and an integer-only use of `invert`.
- [x] Use test descriptors to reject a missing wrapper, an unsupported borrowed result and an ambiguous signature. Exercise an attempted move through a live image loan.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- On work, test commit ff65868 failed on the missing Operation type. The [registry](../../../../docs/tech-direction/rust-bindings.md) implementation in 51b1b67 passed cargo test --workspace --frozen, including invalid descriptor and live loan checks.
- Compared all six see rows byte for byte. Both runs produced 256, 256, an image and 178, then -1 for integer inversion. The image example returned 178 in native, Wasmtime and Node Wasm. [Decision notes](../../../evidence/ADV-BINDINGS-002.json).

## Check for Understanding

1. Why can you reuse the owner after `sample & width` but not move it in `sample & swap grayscale`? Follow the loan IDs in src/checker/loans.rs.
2. How does src/checker/mod.rs select the meaning of `invert` when a shared image loan sits below an integer?
3. Which Rust match and registry test would catch a new operation without a code generator?
4. Where does `red` specify its bounds error and what must an interactive failure discard?
5. Why does a checked word containing `sample` still fail when invoked in a staged expression?
