---
advance:
  id: "ADV-ARM64-007"
  title: "Lay out records, generics and owned collections"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "checker", "runtime", "backend"]
  started_at: "2026-12-21T17:46:34.240+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 45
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

Record fields and concrete generic instances retain type and ownership through calls, projections, sequences and ordered maps.

Depends on [ADV-ARM64-006](ADV-ARM64-006.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Planned implementation tasks

- [ ] Specify native slot widths, aggregate transfer and destruction order. Preserve checker-assigned field positions and concrete generic bodies.
- [ ] Implement bounded sequences, ordered maps and their methods using shared runtime behavior. Meter collection work, including traversal and failed growth.

## Acceptance and evidence

Compare tests/fixtures/direct-records.kf (73), examples/generics.kf (42), sequence and map workloads with native. Cover nested owned strings, mutation after move, iteration order and capacity failure. A swapped pair of same-width fields must produce a different observation.

## Risk and rollback

Diagnose an unqualified aggregate layout before assembly. Keep the scalar handle ABI versioned.

## Check for Understanding

1. Where does a generic instance obtain its concrete field type?
2. What is left after projecting an owned field?
3. Which test distinguishes insertion order from sorted order?
4. How could a swapped field look valid to a size-only check?
