---
advance:
  id: "ADV-CHECKER-005"
  title: "Check Image owners and typed borrows"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "bindings", "runtime", "backend", "repl"]
  started_at: "2026-12-17T16:56:07.461728835+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 0
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: ["public_api"]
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

Let private words move images without confusing an image loan with a string loan. See the [Phase 5 contract](../../../../docs/tech-direction/image-resources.md).

## Behavioral Change

File and prompt checking accept Image owners and enforce the same loan lifetime rules as String. Diagnostics name the failing operation and cite the active loan when applicable.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-CHECKER-005.
- [ ] Generalize the reference types in `src/syntax/` and type formatting. Permit Image only where an owned private value is legal.
- [ ] Resolve binding descriptors from `src/checker/` and use their effects in the dictionary. Generalize clone, drop, swap and borrow operations while retaining the copy whitelist.
- [ ] In `src/checker/loans.rs`, identify all resource owners and release the exact consumed reference. Test both conflict orders and multiple shared loans.
- [ ] Keep Rust matches exhaustive. Until the consumers support images, reject unsupported execution or emission explicitly before side effects.

## Bug Fixes

None recorded.

## Risk + Rollback

An untyped reference could let len consume an image loan or let a string reach invert.

Disable the new names and type at the frontend together. Keep the String and integer regressions.

## Evidence

- [ ] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [ ] Accept the contract’s private pipeline. Reject image exports, escaped references, dup, cloning or moving while borrowed, and wrong resource or access mode.
- [ ] Check both diagnostic spans across swap and verify that two live loans require two releases. Exercise invalid CLI builds with Cargo unavailable.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- How does the checker distinguish &String from &Image?
- Which reference remains live after `sample & swap & drop` and why is an owner drop still invalid?
