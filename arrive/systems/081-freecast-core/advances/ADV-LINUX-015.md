---
advance:
  id: "ADV-LINUX-015"
  title: "Allocate live scalar values under System V x86-64"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "backend"]
  started_at: "2026-12-22T05:31:06.270667+00:00"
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

The shared allocator emits x86-64 ELF commands that preserve System V state across helpers and calls.

Depends on [ADV-ARM64-016](ADV-ARM64-016.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Implementation

The System V target assigns i32 values to the low halves of RBX and R12–R15, with full-width saves and restores. Spills use the checked frame; division and variable shifts retain the established fixed-register sequences. The frame separates pointer-width state, scratch, spills and outgoing arguments, including the seventh spawn argument.

## Acceptance and evidence

The ELF x86-64 C control exercised all five sentinels, spills, zero division, a failed precondition and guarded calls. The missing-restore variant exited 2. The command matrix, scorer and copied programs passed in amd64 Debian. Native x86-64 throughput remains open. [Pressure prologue](../../../evidence/native-optimization/x86-pressure.s) · [Caller results](../../../evidence/native-optimization/x86-registers.json) · [Copied commands](../../../evidence/native-optimization/x86-floor.txt)

## Risk and rollback

Restore stack-only allocation if the ABI or behavior differs. Native x86 performance requires a matching host.

## Check for Understanding

1. Trace pressure with inputs 1 through 12 and ten older cells. What changes if the divisor is zero?
2. Follow one stack argument from [rsi+offset] into [rsp+offset] in x86-pressure.s. Why can the allocator avoid EAX, EDX and ECX?
3. Suppose a function restores EBX after returning the right i32. How does the independent caller detect the damage?
4. Where does the seventh spawn argument go, and which stack alignment must a helper see?
5. Which x86 tests can an emulated Debian host qualify, and which performance comparison needs matching hardware?

[Runnable exercise and worked trace](../../../../docs/learning/native-optimization.md)
