---
advance:
  id: "ADV-BACKEND-001"
  title: "Emit Rust word bodies and three host interfaces"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "core"]
  started_at: "2026-12-17T10:21:23Z"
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

Use the same checked arithmetic on all hosts while giving each host a suitable entry point.

See the [v0.1 contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract).

## Behavioral Change

After this advance:

- Rust locals and calls implement the checked words. Arithmetic wraps identically in debug and release.
- Native and WASI wrappers print main’s integer. Browser wrappers expose the declared integer functions without imports.

## Planned Implementation Tasks

- [ ] Create or confirm the feature branch for ADV-BACKEND-001.
- [ ] Separate internal symbol allocation from the public export table.
- [ ] Write generation tests for math.kf, overflow, target entry requirements, private names and export collisions.
- [ ] Add src/backend/ and wire it into src/lib.rs. Map value IDs to Rust locals and use wrapping_add and wrapping_mul.
- [ ] Generate Rust source and Cargo manifest data for binary and cdylib builds. Validate export names and prevent collisions with runtime symbols.

## Bug Fixes

No defects recorded.

## Risk + Rollback

A source name could collide with the entry wrapper, or an unintended Rust ABI could change a browser result.

Revert the emitter and keep check available independently.

## Evidence

- [ ] Record preparatory tidying separately or explain why none was needed.
- [ ] Capture the failing test and its passing rerun with the implementation.
- [ ] Compile generated Rust for the three target profiles and inspect the browser module for callable exports and an empty import list.

## CI Evidence Notes

Attach the CI run or record external results with `arrive evidence record` after `arrive pr check --strict`.

## Changes Made

Implementation pending.

## Check for Understanding

- How does src/backend/ represent swap without moving an owner?
- Why does the WASI command need a different entry point from the browser module?
