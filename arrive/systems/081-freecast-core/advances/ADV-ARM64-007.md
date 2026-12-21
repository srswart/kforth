---
advance:
  id: "ADV-ARM64-007"
  title: "Lay out records, generics and owned collections"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "checker", "runtime", "backend"]
  started_at: "2026-12-21T17:46:34.240+00:00"
  implementation_completed_at: "2026-12-21T18:42:03.777415+00:00"
  review_time_estimate_minutes: 45
  review_time_actual_minutes: ~
  pr_links: []
  external_refs: []
  reviewability_score: 0
  risk_flags: []
  evidence: ["automation:controls", "tests:e2e", "docs:updated"]
  # Populated by `arrive usage import` / the LiteLLM callback — leave empty when authoring.
  model_usage: []
  schema_version: 2
  mode: implementation
  facets: [software]
  work_products: [production_code]
  status: complete
---

## Objective

Record fields and concrete generic instances retain type and ownership through calls, projections, sequences and ordered maps.

Depends on [ADV-ARM64-006](ADV-ARM64-006.md). [Technical direction](../../../../docs/tech-direction/arm64-macos-direct.md)

## Behavioral change

The ABI represents each aggregate with one owner handle. Nested fields move into the runtime tree in declaration order. Shared projections copy copyable fields. Typed sequences and maps reuse the existing storage implementation and its work accounting.

## Planned implementation tasks

- [x] Specify native slot widths, aggregate transfer and destruction order. Preserve checker-assigned field positions and concrete generic bodies.
- [x] Implement bounded sequences, ordered maps and their methods using shared runtime behavior. Meter collection work, including traversal and failed growth.

## Acceptance and evidence

The 73 and 42 command oracles passed. Nested owner movement, projection, collection ordering, failed growth, copyable record lookup and the swapped-field control passed in the portable corpus. [Qualification and reproduction](../../../../docs/evaluations/arm64-parity.md) · [Exercise and worked answers](../../../../docs/learning/arm64-parity.md)

## Risk and rollback

Diagnose an unqualified aggregate layout before assembly. Keep the scalar handle ABI versioned.

## Check for Understanding

1. Predict both stacks after reversing one (3,7) pair in [the exercise](../../../../docs/learning/arm64-parity.md). Which field error would equal inputs conceal?
2. Follow a string from construction to removal in [the collection helpers](../../../../crates/kforth-arm64-runtime/src/aggregates.rs). Which table entries can be reused?
3. In [map-work](../../../../tests/fixtures/map-work.kf), why can replacement succeed in a full map? Where would a capacity-first implementation fail?
4. How would you distinguish moving a nested string out of a sequence from copying a raw handle to a released allocation? Use the allocations after pop in the sequence workload.
