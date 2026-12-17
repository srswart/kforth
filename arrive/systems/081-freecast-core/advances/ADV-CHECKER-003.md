---
advance:
  id: "ADV-CHECKER-003"
  title: "Check local borrows and run the text example on all hosts"
  system: "081-freecast-core"
  primary_component: "checker"
  components: ["checker", "backend", "hosts", "syntax", "core"]
  started_at: "2026-12-17T10:22:06Z"
  implementation_completed_at: 2026-12-17T11:43:51.657017873Z
  review_time_estimate_minutes: 87
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 46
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

Let a program use temporary references safely even when stack shuffles separate a borrow from its owner.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#acceptance-cases).

## Behavioral Change

- Shared loans can coexist. Exclusive access requires all prior loans to end. Moving or destroying a borrowed owner fails at the offending word with the loan site.
- The complete text.kf returns 4 everywhere. Reference escape and conflicting borrows fail before Cargo runs.

## Planned Implementation Tasks

- [x] Create or confirm the feature branch for ADV-CHECKER-003.
- [x] Keep resource identity independent of stack position in src/checker/.
- [x] Test both loan orders, two outstanding shared loans, moves through a call, reference escape, explicit reference drop and reuse after release.
- [x] Implement &, &mut, push and len. Track active loan spans per owner. Emit Rust references and checked length conversion in src/backend/.
- [x] Add examples/text.kf and extend tests/ to run the full acceptance table and both milestone programs. Verify that dropping the final loan allows mutation.

## Bug Fixes

The first version of the `twice` fixture tried to destroy the owner after reading just one of two shared references. The checker caught it. The corrected fixture consumes both references before dropping the string.

## Risk + Rollback

Tracking positions or ending all loans after one reference is consumed could allow premature destruction. Rust may shorten unused lifetimes beyond kforth rules.

Disable borrowing words and remove their lowering together. Retain the ownership-threading tests and keep the prototype milestone open.

## Evidence

- [x] Record preparatory tidying separately or explain why none was needed.
- [x] Capture the failing test and its passing rerun with the implementation.
- [x] Record negative diagnostics with both source sites and confirm the compiler rejects each case independently of rustc.
- [x] Run math and text on all hosts and record 49 and 4 respectively. Check the UTF-8 case returns 2.
- [x] Inspect emitted Rust for ordinary references, no hidden clone and no unsafe aliasing workaround.

## CI Evidence Notes

Verified locally. No remote CI run recorded. The checkout has no ARRIVE ruleset bundle or lock for PR rule evaluation or attestation.

## Changes Made

### 2026-12-17

- On `work`, b1b649a extracted position and binding formatting with the prior 28 tests green. In e6e620b the CLI reported the first borrow as unsupported, and the unit tests needed a second diagnostic span.
- `src/checker/loans.rs` tracks active references independently of stack order. `src/driver/mod.rs` reports both locations. The invalid fixture fails at line 4, column 5 with the still-live shared borrow at line 2, column 16. The same positions held with CRLF line endings.
- All 34 tests passed in debug and release builds. Formatting and Clippy passed. All 12 contract fragments passed a separate CLI check. The eight invalid cases failed with an empty search path. The four valid cases ran natively and under WASI.
- Inspected the Rust emitted for `examples/text.kf`. It moves the result of `greet` into one mutable local, uses ordinary exclusive and shared references, checks the length conversion and drops the owner. It introduces no clones or unsafe aliasing.
- `python3 tests/hosts.py` passed all 12 program and host combinations on x86-64 Linux with rustc 1.100.1, Chromium 156.0.8078.79 and Wasmtime 36.0.6. Math returned 49, owned strings 7 and text 4. The borrowing fixture returned 10 on command targets. Browser calls returned 2 for the UTF-8 length of é, 2 after reuse, 6 for two reads and −2147483648 for wrapping addition. All four browser modules had zero imports.
- Recorded a loan lookup measurement and an unverified boundary case in [CFUNote import data](../../../evidence/ADV-CHECKER-003.json). Rechecked the older source offset and build isolation claims after their linked files changed. Separate math and text executables retained their results with a common `CARGO_TARGET_DIR`.

## Check for Understanding

- In `tests/fixtures/loan-error.kf`, which reference does the first `drop` consume and how does the checker find the surviving borrow site after `swap`?
- How does `release_then_mutate` in `tests/fixtures/borrowed.kf` demonstrate that the same owner can be borrowed exclusively after both shared references end?
