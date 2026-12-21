---
advance:
  id: "ADV-LINUX-008"
  title: "Lower aggregates, execution tokens and bindings on Linux"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "runtime", "bindings", "backend"]
  started_at: "2026-12-21T19:14:26.767860+00:00"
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

Execute the specialized record, collection, token and binding operations used by the portable native dictionary on either CPU.

Depends on [ADV-LINUX-007](ADV-LINUX-007.md). [Technical direction](../../../../docs/tech-direction/linux-native-direct.md)

## Behavioral change

Share ownership decisions, literal IDs and binding IDs. Lower copies, moves, indirect calls and hidden depth in each instruction emitter. Cover records with nested owners, ordered maps, sequences, compiler recipes that emit execute, image cloning and CRC binding dispatch.

## Acceptance and evidence

Run the existing direct-records, direct-tokens, recipe and direct-bindings controls on both CPUs. Select both same-effect tokens and check 73 and 37. Read the original image after modifying its clone. Change one token or swap equal-width fields and require a failing observation.

## Risk and rollback

Keep a diagnostic on uncovered operations until both target-specific control paths pass.

## Check for Understanding

1. What distinguishes the two same-effect quotations at runtime?
2. Which instruction passes the caller prefix to an indirect call?
3. Why would a shared record projection followed by dropping its owner twice be wrong?
4. What independent pixel or field value exposes an argument-order bug?
