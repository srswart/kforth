---
advance:
  id: "ADV-LINUX-008"
  title: "Lower aggregates, execution tokens and bindings on Linux"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "runtime", "bindings", "backend"]
  started_at: "2026-12-21T19:14:26.767860+00:00"
  implementation_completed_at: "2026-12-21T19:37:40.386664+00:00"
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

Execute the specialized record, collection, token and binding operations used by the portable native dictionary on either CPU.

Depends on [ADV-LINUX-007](ADV-LINUX-007.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Behavioral change

Share ownership decisions, literal IDs and binding IDs. Lower copies, moves, indirect calls and hidden depth in each instruction emitter. Cover records with nested owners, ordered maps, sequences, compiler recipes that emit execute, image cloning and CRC binding dispatch.

## Acceptance and evidence

Run the existing direct-records, direct-tokens, recipe and direct-bindings controls on both CPUs. Select both same-effect tokens and check 73 and 37. Read the original image after modifying its clone. Change one token or swap equal-width fields and require a failing observation.

## Risk and rollback

Keep a diagnostic on uncovered operations until both target-specific control paths pass.

## Observed result

Checked layouts and shared bindings feed each machine's actual call and pointer operations. Selecting two quotations returned 73 and 37. Swapping fields or redirecting the second token failed an independent assertion. Image and binding calls have executed vocabulary witnesses. [Qualification and reproduction](../../../../docs/evaluations/linux-native-direct.md)

## Check for Understanding

Use [src/backend/arm64_macos/aggregate.rs](../../../../src/backend/arm64_macos/aggregate.rs) and the linked evidence.

1. Trace the two equal-width fields that form 73 through the record fixture. What value appears after a swap?
2. Which runtime value selects a quotation, and which checked fact constrains its argument shape?
3. Why must the image clone test inspect the original after the clone is edited?
4. How could you extend the binding table and demonstrate an executed call with the right byte order?
