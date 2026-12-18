---
advance:
  id: "ADV-BINDINGS-002"
  title: "Describe checked Rust bindings independently of the image library"
  system: "081-freecast-core"
  primary_component: "bindings"
  components: ["bindings", "checker", "backend", "runtime", "repl"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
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

[Phase 9](../../../../docs/roadmap.md#phase-9) · [Rust integration](../../../../docs/solution-intent.md#portability-and-rust-integration) · Depends on [ADV-WEB-010](ADV-WEB-010.md)

Make the contract for adding a Rust operation explicit, using the six existing image words to demonstrate what must be preserved.

## Behavioral Change

Every approved operation has a name, checked effect, ownership rules, error policy and implementation for each supported execution path. Help and type checking agree on the contract.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-BINDINGS-002.
- [ ] Inventory `src/bindings/mod.rs`, `src/checker`, `src/runtime` and `src/backend`. Separate stable operation identity and typed effects from Rust function paths, wrapper calls and Cargo details.
- [ ] Define how a binding takes an owner or consumes a shared or exclusive loan, what it returns and how work is charged. Require a specified error mapping for fallible operations. Reject escaping references and unhandled signatures.
- [ ] Move the image operations to the common representation. Preserve the integer and image meanings of `invert`. Validate name collisions, wrapper coverage and dictionary help.
- [ ] Check that user source, generated definitions and staged expressions cannot use registration to invoke arbitrary Rust code or bypass an effect restriction.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

An incomplete operation table could let checking succeed for a call that one execution path cannot handle. Restore the existing image dispatch until every registered effect is covered on both paths.

## Evidence

- [ ] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [ ] Compare help, checked effects and actual results for all six image words before and after migration. Run the existing image program and an integer-only use of `invert`.
- [ ] Use test descriptors to reject a missing wrapper, an unsupported borrowed result and an ambiguous signature. Exercise an attempted move through a live image loan.

## CI Evidence Notes

Record local checks and link the CI run when available.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. What remains on the stack after `sample & width`, and what would change if the binding took the owner?
2. How can `src/checker` resolve the two meanings of `invert` without inspecting a Rust function path?
3. Where should registration fail if an operation has a runtime wrapper but no code generator?
4. What would a wrapper for a fallible Rust function have to specify before its result could safely enter the session?
