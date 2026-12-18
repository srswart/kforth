---
advance:
  id: "ADV-WEB-006"
  title: "Verify and teach Phase 6B across all five execution paths"
  system: "081-freecast-core"
  primary_component: "web"
  components: ["web", "hosts", "core"]
  started_at: "2026-12-18T04:53:51.871724991+00:00"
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

Run arithmetic programs across the compiler targets and REPLs and teach the edge cases. See the [Phase 6B contract](../../../../docs/tech-direction/prototype-contract.md#phase-6b-integers-and-flags).

## Behavioral Change

The playground includes a numeric example and guidance. Versioned exercises and answers cover calculation, debugging and writing code.

## Planned Implementation Tasks

- [ ] Confirm the feature branch for ADV-WEB-006.
- [ ] Verify positive programs and runtime failures across hosts.
- [ ] Publish the playground example and guide.
- [ ] Check the worked examples and solutions against counterexamples.

## Bug Fixes

None recorded.

## Risk + Rollback

A total alone can hide invalid results. A browser that traps for another reason can hide a missing export.

Revert the starter and guide while retaining independently runnable arithmetic fixtures.

## Evidence

- [ ] Record any preparatory tidy separately and capture the failing test and passing rerun.
- [ ] Check native, WASI, compiled browser Wasm, terminal, offline and touch operation.

## CI Evidence Notes

Record local results and link the CI run when available.

## Changes Made

Implementation pending.

## Check for Understanding

- Which intermediate values matter?
- How is a trap observed?
- How is the original state protected?
- How would you catch a plausible wrong solution?
