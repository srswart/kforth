---
advance:
  id: "ADV-LINUX-015"
  title: "Allocate live scalar values under System V x86-64"
  system: "081-freecast-core"
  primary_component: "linux"
  components: ["linux", "backend"]
  started_at: "2026-12-22T05:31:06.270667+00:00"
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

The shared allocator emits x86-64 ELF commands that preserve System V state across helpers and calls.

Depends on [ADV-ARM64-016](ADV-ARM64-016.md). [Design review and policy decisions](../../../../docs/tech-direction/budgets-and-optimization-review.md)

## Planned outcome

Parameterize the shared allocator with rbx and r12–r15. Reserve fixed operands for division and shifts, support spills and parallel copies, and preserve frame alignment and the seventh spawn argument. Keep pointer-width addresses distinct from i32 cells.

## Acceptance and evidence

Compare both optimization levels for high pressure, division/remainder, variable shifts, nested worker spawn and returning through a trap. Use tests/linux_direct/abi.c and the independent result slot. Inspect the native ELF and disassembly. Record hardware versus emulated execution.

## Risk and rollback

Restore stack-only allocation if the ABI or behavior differs. Native x86 performance requires a matching host.

## Check for Understanding

1. What happens to a live value in a divide operand register?
2. Where does the seventh spawn argument go?
3. Why is a correct result insufficient if r12 changes?
4. Which checks can an emulator support before native timing?
