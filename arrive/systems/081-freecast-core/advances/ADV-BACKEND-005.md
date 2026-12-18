---
advance:
  id: "ADV-BACKEND-005"
  title: "Experiment with direct Wasm emission from checked instructions"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "core", "hosts", "checker"]
  started_at: "2026-12-18T15:52:42.017335220+00:00"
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

[Phase 15](../../../../docs/roadmap.md#phase-15) · [Build and host contract](../../../../docs/tech-direction/prototype-contract.md#build-and-host-contract) · Follows [ADV-HOSTS-007](ADV-HOSTS-007.md)

Test whether a small direct emitter changes the cost of generating and running correct Wasm.

## Behavioral Change

An opt-in experiment produces a validated Wasm module for a documented integer subset. Inputs outside the subset get an explicit diagnostic. Normal builds keep the Rust backend.

## Planned Implementation Tasks

- [ ] Confirm the working branch for ADV-BACKEND-005.
- [ ] Choose the supported instruction set and export signatures. Consume the same checked operations as the Rust backend and preserve the existing validation boundary.
- [ ] Emit and validate the module. Run matching browser exports through both routes and compare results, traps and artifact characteristics.
- [ ] Repeat the baseline measurements and document what the experiment supports, where it fails and whether to extend it.

## Bug Fixes

None recorded at planning time.

## Risk + Rollback

A fast path could silently omit checks or alter arithmetic. Reject unsupported programs and disable the experiment if differential checks fail.

## Evidence

- [ ] Record the failing test and passing rerun. Keep preparatory refactoring separate.
- [ ] Compare an exported integer calculation against independent answers and the Rust route. Include negative inputs and wrapping at the signed limit.
- [ ] Reject an unsupported operation explicitly and a malformed source at the original checker. Report matched measurements even if no speedup appears.

## CI Evidence Notes

Record local checks and link any CI run during implementation.

## Changes Made

Planned. Work has not started.

## Check for Understanding

1. What signed result should adding one to 2147483647 produce in both modules?
2. Where does the direct emitter receive its input after parsing and ownership checking?
3. Why could two emitters agree on a wrong answer, and which check would reveal it?
4. If build time improves but startup slows down, which measurements matter for a page loaded once and called many times?
