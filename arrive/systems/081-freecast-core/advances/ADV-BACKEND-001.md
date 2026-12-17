---
advance:
  id: "ADV-BACKEND-001"
  title: "Emit Rust word bodies and three host interfaces"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "core"]
  started_at: "2026-12-17T10:21:23Z"
  implementation_completed_at: 2026-12-17T10:50:35.572737466Z
  review_time_estimate_minutes: 38
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 18
  risk_flags: ["public_api"]
  evidence: [tdd:red-green, tests:unit, tests:integration]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  practices:
    tidy_first:
      status: not_applicable
      rationale: New module with an existing interface for integration.
    tdd:
      status: applied
  status: complete
---

## Objective

Use the same checked arithmetic on all hosts while giving each host a suitable entry point.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract).

## Behavioral Change

- Rust locals and calls implement the checked words. Arithmetic wraps identically in debug and release.
- Native and WASI wrappers print main’s integer. Browser wrappers expose the declared integer functions without imports.

## Planned Implementation Tasks

- [x] Create or confirm the feature branch for ADV-BACKEND-001.
- [x] Separate internal symbol allocation from the public export table.
- [x] Write generation tests for math.kf, overflow, target entry requirements, private names and export collisions.
- [x] Add src/backend/ and wire it into src/lib.rs. Map value IDs to Rust locals and use wrapping_add and wrapping_mul.
- [x] Generate Rust source and Cargo manifest data for binary and cdylib builds. Validate export names and prevent collisions with runtime symbols.

## Bug Fixes

No defects recorded.

## Risk + Rollback

A source name could collide with the entry wrapper, or an unintended Rust ABI could change a browser result.

Revert the emitter and keep check available independently.

## Evidence

- [x] Record preparatory tidying separately or explain why none was needed.
- [x] Capture the failing test and its passing rerun with the implementation.
- [x] Compile generated Rust for the three target profiles and inspect the browser module for callable exports and an empty import list.

## CI Evidence Notes

Verified locally. No remote CI run recorded. The checkout has no ARRIVE ruleset bundle or lock for PR rule evaluation or attestation.

## Changes Made

### 2026-12-17

- Added five backend tests on `work` in 770a1b1. They could not compile before the new target, package and emitter API existed. All passed after implementing `src/backend/mod.rs`. The checker already supplied the required IDs and types.
- Built the generated math packages offline. Both command targets printed 49. A JavaScript runtime inspected the browser module, found no imports and returned 144 and 49 from the two exported functions. The full browser run belongs to ADV-HOSTS-001.

## Check for Understanding

- Why can `emit_word` skip a swap but still produce the correct operand order?
- How does `emit_export` keep source names out of Rust function identifiers?
