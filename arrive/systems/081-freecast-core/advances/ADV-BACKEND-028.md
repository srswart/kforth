---
advance:
  id: "ADV-BACKEND-028"
  title: "Keep compatible loop values in the same register"
  system: "081-freecast-core"
  primary_component: "backend"
  components: ["backend", "arm64", "linux"]
  started_at: "2026-12-22T09:18:05.417806+00:00"
  implementation_completed_at: ~
  review_time_estimate_minutes: 35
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
  facets: ["software"]
  work_products: ["production_code"]
  status: planned
---

## Objective

The native allocator reuses compatible registers for loop-carried scalar values, reducing repeated renaming in xorshift.

Depends on [ADV-BACKEND-027](ADV-BACKEND-027.md). [Design and acceptance protocol](../../../../docs/tech-direction/native-loop-efficiency.md)

## Planned outcome

Add a bounded preference to allocation.rs for verified loop input/result pairs. Respect interference, all incoming edges, saved return-stack values, calls and parallel reads; allow reuse only for safe operand placements. Keep conservative allocation or spilling when the preference cannot be honored.

## Acceptance and evidence

Inspect the executed xorshift loop before and after. Add overlapping live inputs, both loop exits, nested loops, a saved r@ value and a pressure counterexample. Run tests/bench/native_registers.py and native_growth.py. Compare register-only changes against the original level-one compiler with the same loop trip counts, including zero and one.

## Risk and rollback

Incorrect reuse can surface only on a later iteration. Disable preferences independently while retaining the tested parallel-copy scheduler.

## Check for Understanding

1. Predict 7 invariant-loop in the existing native fixture. Which value must survive all three trips?
2. When can the old operand share its home with an instruction result?
3. Why did simplifying the branches in the original xorshift loop fail to explain its time?
4. How would a second use after the loop or an alternate predecessor change the allocation decision?
