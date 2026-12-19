---
advance:
  id: "ADV-BACKEND-013"
  title: "Represent records and ownership-aware specializations"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "checker", "hosts", "core"]
  started_at: "2026-12-19T13:07:24Z"
  implementation_completed_at: ~
  review_time_estimate_minutes: 95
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
  status: in_progress
---

## Objective

[Phase 16](../../../../docs/roadmap.md#phase-16) · [Design reference](../../../../docs/tech-direction/prototype-contract.md#phase-11-records-and-generic-words) · Follows [ADV-BACKEND-012](ADV-BACKEND-012.md)

Lower nested record construction, field selection, loans and concrete generic bodies using checked type identities.

## Behavioral Change

Library calls can pass a record through a generic helper and recover owned text with the same rules as compiled Rust.

## Planned Implementation Tasks

- [ ] Confirm the working branch and inspect the affected components with CFUNote.
- [ ] Derive private field layouts from checked declarations. Exercise scalar and owning records with `examples/records.kf` and `examples/generics.kf`.
- [ ] Implement construction, projection, moves, release and specialization reuse. Include the shared `Base::Factor` from `examples/library`.

## Bug Fixes

No defect recorded at planning time.

## Risk + Rollback

A name-based cache may mix distinct module types. Key by resolved identity and suspend affected layouts on a collision.

## Evidence

- [ ] Compare `pack(3,7) = 37`, `score(3,7) = 40` and `measure(37) = 42`. Verify library exports `combined(4) = 20` and `difference(4) = 4`.
- [ ] Reject a duplicated owning label and a mismatched module type. Confirm a copyable point may still be duplicated.
- [ ] Record the failing case and passing rerun. Identify any separate preparatory refactor or explain why none was needed.

## CI Evidence Notes

Record the revision, exact checks and results here when implemented. Link the corresponding CI run.

## Changes Made

Planned. Implementation has not started.

## Check for Understanding

1. Why do the same coordinates produce 37 in `pack` and 40 in `score`?
2. How does `keep` in `examples/generics.kf` reach two different concrete layouts?
3. Which mistake could release a nested string twice after field selection?
4. How would you prove that records with identical field names in different modules retain distinct types?
