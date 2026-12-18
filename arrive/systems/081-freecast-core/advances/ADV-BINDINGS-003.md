---
advance:
  id: "ADV-BINDINGS-003"
  title: "Expose one additional portable Rust crate through a reviewed word"
  system: "081-freecast-core"
  primary_component: "bindings"
  components: ["bindings", "core", "checker", "runtime", "backend", "web", "repl"]
  started_at: "2026-12-18T06:08:14.098103344+00:00"
  implementation_completed_at: 2026-12-18T13:52:47.461598424Z
  review_time_estimate_minutes: 114
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 59
  risk_flags: ["new_dependency"]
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

[Phase 9](../../../../docs/roadmap.md#phase-9) · [Rust integration](../../../../docs/solution-intent.md#portability-and-rust-integration) · Depends on [ADV-CORE-008](ADV-CORE-008.md)

Exercise the entire binding process with a real third-party crate and a small, independently testable operation.

## Behavioral Change

A kforth program can call a new word in compiled programs and both interactive engines. A proposed example computes an IEEE CRC-32 checksum of borrowed UTF-8 text and returns the 32 result bits in an i32 cell.

## Planned Implementation Tasks

- [x] Confirm the working branch for ADV-BINDINGS-003.
- [x] Compare candidate crates for portability, maintenance, licenses, feature costs and unsafe or build-time code. Record the decision and exact version in `docs/tech-direction/`. If another operation is chosen, update the demonstration and independent checks together.
- [x] Describe the word, stack effect, error behavior, cost and target support. For the checksum example define the bytes, CRC variant and signed display of the returned bits. Use a shared loan and preserve the owner.
- [x] Add the reviewed dependency, lock changes and a shared Rust wrapper. Update component selectors for new paths. Connect the descriptor, checker, interpreter, generated Rust, browser build and dictionary help.
- [x] Add a small `.kf` example, an ownership trace and a repair exercise. Show how to reuse the original value and diagnose an invalid call. Record the new practice prompt, separate answer and any qualifying CFUNotes.

## Bug Fixes

None recorded.

## Risk + Rollback

A target-specific default feature could silently introduce a host import or change the calculation. Remove the new registration, wrapper and dependency as a unit and rerun the existing image and arithmetic examples.

## Evidence

- [x] Keep any preparatory refactor separate. Record the failing test and passing rerun.
- [x] Compare the new word with trusted results for empty and nonempty inputs. Reuse the owner after the call and inspect `see` in both REPLs. Record the artifact size impact.
- [x] Check a missing loan and a conflicting exclusive loan. Try to name an unregistered crate operation and verify that it fails during checking.

## CI Evidence Notes

Verified locally. No remote CI run recorded.

## Changes Made

### 2026-12-18

- On work, c1be87e failed on an unknown checksum word. c29e132 passed all four binding tests, the full workspace suite and Clippy. Selected crc 3.4.0 and crc-catalog 2.5.0. Existing component globs already cover the new paths. [Review and measured sizes](../../../../docs/tech-direction/rust-bindings.md#crc-32-review-for-v070).
- Native and WASI returned -873187034. Node verified the import-free Wasm exports for the same input, empty text, é and reuse. Checked dictionary help in the terminal and offline Chromium at 1280, 390 and 320 pixels. [Lessons](../../../../docs/learning/phase-9.md) and eight new exercises with controls passed local checks. [Notes](../../../evidence/ADV-BINDINGS-003.json).

## Check for Understanding

1. Which two items survive `"abc" string & crc32` and what does `drop & len` do next?
2. Where do the byte conversion, stack contract and generated Cargo requirements live?
3. Why charge the text budget on each shared read and how does the repeating test distinguish a budget failure from bad syntax?
4. How does rejecting `crc::Crc` differ from rejecting `crc32c`, and why test both?
5. What evidence would a crate with CPU-specific unsafe code need before admission on Wasm?
