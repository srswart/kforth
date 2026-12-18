---
advance:
  id: "ADV-CHECKER-005"
  title: "Check Image owners and typed borrows"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "syntax", "bindings", "runtime", "backend", "repl"]
  started_at: "2026-12-17T16:56:07.461728835+00:00"
  implementation_completed_at: 2026-12-18T00:55:09.826017808Z
  review_time_estimate_minutes: 44
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 20
  risk_flags: ["public_api"]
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

Let private words move images without confusing an image loan with a string loan. See the [Phase 5 contract](../../../../docs/tech-direction/image-resources.md).

## Behavioral Change

File and prompt checking accept Image owners and enforce the same loan lifetime rules as String. Diagnostics name the failing operation and cite the active loan when applicable.

## Planned Implementation Tasks

- [x] Confirm the feature branch for ADV-CHECKER-005.
- [x] Generalize the reference types in `src/syntax/` and type formatting. Permit Image only where an owned private value is legal.
- [x] Resolve binding descriptors from `src/checker/` and use their effects in the dictionary. Generalize clone, drop, swap and borrow operations while retaining the copy whitelist.
- [x] In `src/checker/loans.rs`, identify all resource owners and release the exact consumed reference. Test both conflict orders and multiple shared loans.
- [x] Keep Rust matches exhaustive. Until the consumers support images, reject unsupported execution or emission explicitly before side effects.

## Bug Fixes

None recorded.

## Risk + Rollback

An untyped reference could let len consume an image loan or let a string reach invert.

Disable the new names and type at the frontend together. Keep the String and integer regressions.

## Evidence

- [x] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [x] Accept the contract’s private pipeline. Reject image exports, escaped references, dup, cloning or moving while borrowed, and wrong resource or access mode.
- [x] Check both diagnostic spans across swap and verify that two live loans require two releases. Exercise invalid CLI builds with Cargo unavailable.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- Extracted reference release with all previous library tests green. The new cases initially failed on unknown Image signatures and unreserved words. The full workspace and Clippy now pass.
- The CLI test rejects destruction at 3:5 while retaining the shared loan at 2:12 with Cargo unavailable. Typed binding descriptors also supply the dictionary.

## Check for Understanding

- How does the reference tag prevent len from consuming an image?
- Which ID does the first drop remove in tests/fixtures/image-loan-error.kf?
