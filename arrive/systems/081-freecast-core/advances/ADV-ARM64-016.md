---
advance:
  id: "ADV-ARM64-016"
  title: "Allocate live scalar values on AArch64"
  system: "081-freecast-core"
  primary_component: "arm64"
  components: ["arm64", "backend", "linux"]
  started_at: "2026-12-22T05:31:06.262537+00:00"
  implementation_completed_at: "2026-12-22T08:04:36.707135+00:00"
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

Mach-O and ELF AArch64 functions retain eligible live i32 values in registers and spill safely.

Depends on [ADV-HOSTS-024](ADV-HOSTS-024.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Implementation

The native allocator builds conservative live intervals for checked i32 identities, extends values across enclosing back edges and keeps probe and word results live through return. Linear scan assigns x19–x28. Every used register is saved at full width in a 16-byte-aligned frame. Handles keep addressable homes. Parallel transfers stage overlapping sources before writing destinations.

## Acceptance and evidence

The independently linked caller forced twelve live inputs, checked ten register sentinels on success and division failure, and detected a removed restore. The loop control reads an invariant from the return stack on three trips. Both Mach-O and ELF passed the native inventory, worker cases and the same seven compiled assertions. [Mach-O pressure prologue](../../../evidence/native-optimization/macos-pressure.s) · [ELF prologue](../../../evidence/native-optimization/linux-pressure.s) · [Intermediate arithmetic observation](../../../evidence/ADV-ARM64-016.json)

## Risk and rollback

Use the existing stack-home lowering on a target that fails ABI or parity controls.

## Check for Understanding

1. Predict the accumulator after each trip through invariant-loop in tests/bench/native-registers.kf. Which value is still live after its last textual read?
2. Trace one spilled input and one register input in the Mach-O pressure prologue. Which restore width does the C caller require?
3. If a loop exchanges two values, how would an eager first store change the second copy? Where does frame.rs stage overlapping moves?
4. Why did register allocation alone leave scratch moves in xorshift? Which operations can registers.rs now issue directly?
5. Add a live Buffer to a scalar word. Which values are candidates in allocation.rs and which keep addressable homes?

[Runnable exercise and worked trace](../../../../docs/learning/native-optimization.md)
