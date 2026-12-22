---
advance:
  id: "ADV-ARM64-016"
  title: "Allocate live scalar values on AArch64"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "backend", "linux"]
  started_at: "2026-12-22T05:31:06.262537+00:00"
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

Mach-O and ELF AArch64 functions retain eligible live i32 values in registers and spill safely.

Depends on [ADV-HOSTS-024](ADV-HOSTS-024.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Implement shared control-flow liveness and linear scan with a target register policy. Model both incoming loop edges, calls and return-stack lifetimes. Use x19–x28 as eligible, reserve x18 and frame/link registers, save and restore used callee-saved registers, keep handles in homes and preserve alignment.

## Acceptance and evidence

Use an independent C caller with preserved-register sentinels, a fixture with more live scalars than registers, parallel loop moves and success/trap returns. Inspect spills, stack alignment, Mach-O and ELF prologues and both worker completion orders.

## Risk and rollback

Use the existing stack-home lowering on a target that fails ABI or parity controls.

## Check for Understanding

1. Which values cross a loop back-edge?
2. Why can two coalesced values still need separate homes at a join?
3. Who restores x19 on a trap return?
4. Which fixture forces an actual spill?
